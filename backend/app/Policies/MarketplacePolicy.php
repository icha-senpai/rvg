<?php

namespace App\Policies;

use App\Domain\AccessControl\RoleHierarchy;
use App\Models\SquadronMember;
use App\Models\User;
use Illuminate\Support\Facades\DB;

class MarketplacePolicy
{
    public function manageOrganization(User $user): bool
    {
        return $user->roles->contains(fn ($role) => in_array($role->slug, ['director', 'tech_director'], true));
    }

    public function fulfillContracts(User $user): bool
    {
        return $this->manageOrganization($user) || (
            RoleHierarchy::userAtLeast($user, 'commander')
            && DB::table('market_contract_delegates')->where('user_id', $user->id)->exists()
        );
    }

    public function squadronIds(User $user, bool $commandOnly = false): array
    {
        return SquadronMember::query()->active()->where('user_id', $user->id)
            ->whereHas('squadron', fn ($query) => $query->active())
            ->when($commandOnly, fn ($query) => $query->whereIn('role', [SquadronMember::ROLE_LEADER, SquadronMember::ROLE_LIEUTENANT]))
            ->pluck('squadron_id')->map(fn ($id) => (int) $id)->all();
    }

    public function representSquadron(User $user, ?int $squadronId): bool
    {
        return $squadronId === null || in_array($squadronId, $this->squadronIds($user, true), true);
    }
}
