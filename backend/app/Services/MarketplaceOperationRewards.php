<?php

namespace App\Services;

use App\Domain\AccessControl\RoleHierarchy;
use App\Models\Operation;
use App\Models\User;
use App\Policies\MarketplacePolicy;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

class MarketplaceOperationRewards
{
    public const TIERS = [5, 10, 20];

    public function __construct(private MarketplacePolicy $policy, private MarketplaceTokens $tokens) {}

    public function forPage(?User $user, Operation $operation): array
    {
        $reward = $operation->activityReward;
        $manage = $user && $this->policy->manageOrganization($user);
        $canPropose = $user && RoleHierarchy::userAtLeast($user, 'commander') && $user->can('update', $operation);

        return [
            'amount' => $reward && ($reward->approved_at || $manage || $canPropose) ? $reward->amount : null,
            'approved' => (bool) $reward?->approved_at,
            'paid' => (bool) $reward?->paid_at,
            'can_propose' => $canPropose && ! $reward?->approved_at && $this->planning($operation),
            'can_approve' => $manage && $reward && ! $reward->approved_at && $this->planning($operation),
            'can_pay' => $manage && $reward?->approved_at && ! $reward->paid_at && $operation->isCompleted(),
            'tiers' => self::TIERS,
            'url' => route('marketplace.operation-reward', $operation, false),
        ];
    }

    public function change(User $actor, Operation $operation, string $action, ?int $amount): void
    {
        if ($action === 'propose') {
            abort_unless(RoleHierarchy::userAtLeast($actor, 'commander') && $actor->can('update', $operation), 403);
        } else {
            abort_unless($this->policy->manageOrganization($actor), 403);
        }

        DB::transaction(function () use ($actor, $operation, $action, $amount) {
            $operation = Operation::query()->lockForUpdate()->findOrFail($operation->id);
            $query = DB::table('market_operation_rewards')->where('operation_id', $operation->id);
            $reward = $query->first();

            if ($action === 'propose' && ! $reward?->approved_at && $this->planning($operation)) {
                $query->updateOrInsert(['operation_id' => $operation->id], [
                    'amount' => $amount, 'proposed_by' => $actor->id, 'created_at' => now(), 'updated_at' => now(),
                ]);

                return;
            }

            if ($action === 'approve' && $reward && ! $reward->approved_at && $this->planning($operation)) {
                if ((int) $reward->amount !== $amount) {
                    throw ValidationException::withMessages(['reward' => 'The proposed amount changed. Review it before approving.']);
                }
                $query->update(['approved_by' => $actor->id, 'approved_at' => now(), 'updated_at' => now()]);

                return;
            }

            if ($action === 'pay' && $reward?->approved_at && ! $reward->paid_at && $operation->isCompleted()) {
                $ids = collect($operation->after_action_attendance_user_ids ?? [])->map(fn ($id) => (int) $id)->unique()->all();
                $attendees = User::query()->whereIn('id', $ids)->orderBy('id')->pluck('id');

                if (blank($operation->after_action_report) || $attendees->isEmpty()) {
                    throw ValidationException::withMessages(['reward' => 'Save the After Action Report with confirmed attendees before paying rewards.']);
                }

                foreach ($attendees as $id) {
                    $this->tokens->record($id, $reward->amount, 'operation', $operation->id, $actor->id);
                }
                $query->update(['paid_at' => now(), 'updated_at' => now()]);

                return;
            }

            throw ValidationException::withMessages(['reward' => 'This operation cannot change rewards at its current stage.']);
        }, 3);
    }

    private function planning(Operation $operation): bool
    {
        return $operation->isDraft() || ($operation->isPublished() && $operation->starts_at?->isFuture());
    }
}
