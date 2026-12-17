<?php

namespace App\Domain\AccessControl;

use App\Domain\Squadrons\Enums\SquadronMembershipStatus;
use App\Domain\Squadrons\Enums\SquadronRole;
use App\Models\Operation;
use App\Models\Squadron;
use App\Models\User;

class OperationAccessService
{
    public function __construct(
        protected SharedAccessService $shared,
        protected SquadronMembershipReadService $memberships
    ) {}

    public function canViewAnyOperation(User $user): bool
    {
        if ($this->shared->isDirectorLike($user)) {
            return true;
        }

        return $this->shared->can($user, 'operation.view');
    }

    public function canViewOperation(User $user, Operation $operation): bool
    {
        if ($this->shared->isDirectorLike($user)) {
            return true;
        }

        if ($operation->isIdeaDraft()) {
            return (int) $operation->created_by === (int) $user->id;
        }

        if ($this->shared->can($user, 'operation.view')) {
            return true;
        }

        if ($operation->visibility === 'open') {
            return true;
        }

        if ($operation->visibility === 'private') {
            return (int) $operation->created_by === (int) $user->id;
        }

        if ($operation->visibility === 'squadron') {
            return $this->matchesSquadronAudience($user, $operation);
        }

        return false;
    }

    public function canCreateOperation(User $user, ?Squadron $squadron = null): bool
    {
        if ($this->shared->isDirectorLike($user)) {
            return true;
        }

        if (! $squadron) {
            // The unscoped create gate also opens the editor; the save still requires an owning squadron.
            return $this->shared->atLeast($user, 'lieutenant') || $this->requiresLieutenantSquadron($user);
        }

        if ($this->requiresLieutenantSquadron($user)) {
            return $this->shared->isSquadronLieutenant($user, $squadron);
        }

        if ($this->shared->atLeast($user, 'lieutenant')) {
            return $this->shared->isSquadronMember($user, $squadron);
        }

        return false;
    }

    /**
     * Whether the user may tag the squadron on an operation or settle into its ledger.
     */
    public function canAssignOperationSquadron(User $user, Squadron $squadron): bool
    {
        if ($this->shared->isDirectorLike($user)) {
            return true;
        }

        return $this->isOwningSquadronCommand($user, $squadron);
    }

    public function canUpdateOperation(User $user, Operation $operation): bool
    {
        return $this->canFullyManageOperation($user, $operation);
    }

    public function canDeleteOperation(User $user, Operation $operation): bool
    {
        if ($operation->isPublished() || $operation->isInProgress()) {
            return $this->canManageOperation($user, $operation);
        }

        return $this->canUpdateOperation($user, $operation);
    }

    public function canManageOperationMembers(User $user, Operation $operation): bool
    {
        return $this->canFullyManageOperation($user, $operation);
    }

    public function canViewOperationSlots(User $user, Operation $operation): bool
    {
        return $this->canFullyManageOperation($user, $operation);
    }

    public function canAssignOperationSlots(User $user, Operation $operation): bool
    {
        return $this->canViewOperationSlots($user, $operation);
    }

    public function canAdjustOperationStats(User $user, Operation $operation): bool
    {
        return $this->canFullyManageOperation($user, $operation);
    }

    public function canManageAfterActionReport(User $user, Operation $operation): bool
    {
        if (! $operation->isCompleted()) {
            return false;
        }

        return $this->canFullyManageOperation($user, $operation);
    }

    public function canManageOperation(User $user, Operation $operation): bool
    {
        if ($this->requiresLieutenantSquadron($user)) {
            return $operation->visibility === 'squadron'
                && $operation->squadron_id
                && $this->shared->squadronMembershipForId($user, (int) $operation->squadron_id)?->role === SquadronRole::Lieutenant->value
                && (! $operation->isIdeaDraft() || (int) $operation->created_by === (int) $user->id);
        }

        return $this->canFullyManageOperation($user, $operation);
    }

    public function requiresLieutenantSquadron(User $user): bool
    {
        if ($this->shared->atLeast($user, 'cit')) {
            return false;
        }

        return $this->shared->atLeast($user, 'lieutenant')
            || $user->squadrons->contains(fn (Squadron $squadron) => $squadron->pivot->membership_status === SquadronMembershipStatus::Active->value
                && $squadron->pivot->role === SquadronRole::Lieutenant->value);
    }

    protected function canFullyManageOperation(User $user, Operation $operation): bool
    {
        if ($this->shared->isDirectorLike($user)) {
            return true;
        }

        if ($operation->isIdeaDraft()) {
            return (int) $operation->created_by === (int) $user->id;
        }

        $squadron = $this->memberships->squadronForOperation($operation);

        if (! $squadron) {
            return (int) $operation->created_by === (int) $user->id;
        }

        return $this->isOwningSquadronCommand($user, $squadron);
    }

    protected function isOwningSquadronCommand(User $user, Squadron $squadron): bool
    {
        return $this->shared->isSquadronLeader($user, $squadron)
            || $this->shared->isSquadronLieutenant($user, $squadron)
            || (int) $squadron->leader_id === (int) $user->id;
    }

    protected function matchesSquadronAudience(User $user, Operation $operation): bool
    {
        if ($operation->squadron_id && $this->shared->squadronMembershipForId($user, (int) $operation->squadron_id) !== null) {
            return true;
        }

        $squadronNames = collect(explode(',', (string) ($operation->squadron_name ?? '')))
            ->map(fn (string $name) => trim($name))
            ->filter()
            ->values();

        if ($squadronNames->isEmpty()) {
            return false;
        }

        return $user->squadronMemberships()
            ->active()
            ->whereHas('squadron', function ($query) use ($squadronNames) {
                $query->whereIn('name', $squadronNames->all());
            })
            ->exists();
    }
}
