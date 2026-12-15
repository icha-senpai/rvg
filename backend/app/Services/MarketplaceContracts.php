<?php

namespace App\Services;

use App\Domain\AccessControl\RoleHierarchy;
use App\Models\Squadron;
use App\Models\User;
use App\Policies\MarketplacePolicy;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

class MarketplaceContracts
{
    public function __construct(private MarketplacePolicy $policy, private MarketplaceTokens $tokens) {}

    public function create(User $actor, array $data): void
    {
        abort_unless($this->policy->manageOrganization($actor), 403);
        $data['item_rate'] ??= 0;
        $this->require($data['token_rate'] > 0 || $data['item_rate'] > 0, 'Set a token or item reward before publishing.');
        $this->require(empty($data['squadron_id']) || $data['token_rate'] == 0,
            'Squadron contracts award shared items, not tokens to a single representative.');

        DB::transaction(function () use ($data) {
            if (! empty($data['squadron_id'])) {
                $data['squadron_name'] = Squadron::query()->active()->lockForUpdate()->findOrFail($data['squadron_id'])->name;
            }
            if (! empty($data['reward_stock_id'])) {
                $stock = DB::table('market_stock')->where('id', $data['reward_stock_id'])->lockForUpdate()->firstOrFail();
                $reserve = $data['item_rate'] * ($data['mode'] === 'whole' ? 1 : $data['target']);
                $this->require($stock->available >= $reserve, 'There is not enough unreserved stock for this reward.');
                DB::table('market_stock')->where('id', $stock->id)->decrement('available', $reserve, ['updated_at' => now()]);
            }

            DB::table('market_contracts')->insert([...$data, 'created_at' => now(), 'updated_at' => now()]);
        }, 3);
    }

    public function change(User $actor, int $id, string $action): void
    {
        if (in_array($action, ['pause', 'resume', 'close'], true)) {
            abort_unless($this->policy->manageOrganization($actor), 403);
        }

        DB::transaction(function () use ($actor, $id, $action) {
            $query = DB::table('market_contracts')->where('id', $id);
            $contract = $query->lockForUpdate()->firstOrFail();
            $pending = DB::table('market_turn_ins')->where('contract_id', $id)->where('status', 'pending');

            if (in_array($action, ['claim', 'release'], true)) {
                abort_unless($this->canContribute($actor, $contract), 403);
                $this->require($contract->status === 'open' && $contract->mode === 'whole', 'This contract cannot be claimed.');
                $this->require(! $pending->exists(), 'A handoff is already awaiting review.');

                if ($action === 'release') {
                    abort_unless((int) $contract->claimed_by === (int) $actor->id, 403);
                    $changes = ['claimed_by' => null, 'claim_until' => null];
                } else {
                    $this->require(! $this->activeClaim($contract), 'Another member has already claimed this contract.');
                    $changes = ['claimed_by' => $actor->id, 'claim_until' => now()->addDays(3)];
                }
            } else {
                $status = match ($action) {
                    'pause' => 'paused', 'resume' => 'open', 'close' => 'closed',
                };
                $this->require($action === 'resume' ? $contract->status === 'paused' : in_array($contract->status, ['open', 'paused'], true),
                    'This contract cannot be changed.');

                if ($action === 'close') {
                    $this->require(! $pending->exists(), 'Resolve pending turn-ins before closing this contract.');
                    if ($contract->reward_stock_id) {
                        $units = $contract->mode === 'whole' ? 1 : $contract->target - $contract->accepted;
                        DB::table('market_stock')->where('id', $contract->reward_stock_id)
                            ->increment('available', $units * $contract->item_rate, ['updated_at' => now()]);
                    }
                }

                $changes = ['status' => $status];
            }

            $query->update([...$changes, 'updated_at' => now()]);
        }, 3);
    }

    public function submit(User $actor, int $id, int $quantity, ?string $notes): void
    {
        DB::transaction(function () use ($actor, $id, $quantity, $notes) {
            $contract = DB::table('market_contracts')->where('id', $id)->lockForUpdate()->firstOrFail();
            abort_unless($this->canContribute($actor, $contract), 403);
            $this->require($contract->status === 'open', 'This contract is no longer accepting turn-ins.');

            $pending = DB::table('market_turn_ins')->where('contract_id', $id)->where('status', 'pending');
            $this->require(! (clone $pending)->where('user_id', $actor->id)->exists(), 'You already have a turn-in awaiting review.');

            if ($contract->mode === 'whole') {
                $this->require($this->activeClaim($contract) && (int) $contract->claimed_by === (int) $actor->id,
                    'Claim this contract before recording its handoff.');
                $this->require(! $pending->exists(), 'A handoff is already awaiting review.');
                $this->require($quantity === (int) $contract->target, 'A whole-job contract requires the full quantity.');
            }

            $this->require($quantity <= $contract->target - $contract->accepted, 'The amount exceeds the remaining target.');
            DB::table('market_turn_ins')->insert([
                'contract_id' => $id, 'user_id' => $actor->id, 'quantity' => $quantity,
                'notes' => $notes, 'created_at' => now(), 'updated_at' => now(),
            ]);
        }, 3);
    }

    public function review(User $actor, int $id, string $action, int $accepted): void
    {
        abort_unless($this->policy->fulfillContracts($actor), 403);

        DB::transaction(function () use ($actor, $id, $action, $accepted) {
            $query = DB::table('market_turn_ins')->where('id', $id);
            $contractId = (clone $query)->firstOrFail()->contract_id;
            $contractQuery = DB::table('market_contracts')->where('id', $contractId);
            $contract = $contractQuery->lockForUpdate()->firstOrFail();
            $turn = $query->lockForUpdate()->firstOrFail();
            abort_if((int) $turn->user_id === (int) $actor->id, 403);

            if ($action === 'deliver') {
                $this->require($turn->status === 'accepted' && $contract->reward_stock_id && ! $turn->reward_delivered_at,
                    'There is no outstanding item reward for this turn-in.');
                $query->update(['reward_delivered_at' => now(), 'updated_at' => now()]);

                return;
            }

            $this->require($turn->status === 'pending', 'This turn-in has already been reviewed.');

            if ($action === 'reject') {
                $query->update(['status' => 'rejected', 'handled_by' => $actor->id, 'updated_at' => now()]);

                return;
            }

            $this->require($contract->status === 'open', 'Resume this contract before accepting turn-ins.');
            if ($contract->mode === 'whole') {
                $this->require($accepted === (int) $contract->target, 'A whole-job contract requires the full quantity.');
            }
            $remaining = $contract->target - $contract->accepted;
            $this->require($accepted > 0 && $accepted <= min($turn->quantity, $remaining), 'Accept no more than the submitted quantity or remaining target.');
            $multiplier = $contract->mode === 'whole' ? 1 : $accepted;

            if ($contract->token_rate > 0) {
                $this->tokens->record($turn->user_id, $contract->token_rate * $multiplier, 'contract', $id, $actor->id);
            }

            $query->update([
                'status' => 'accepted', 'quantity_accepted' => $accepted, 'handled_by' => $actor->id, 'updated_at' => now(),
            ]);
            $contractQuery->update([
                'accepted' => $contract->accepted + $accepted, 'status' => $accepted === $remaining ? 'completed' : 'open', 'updated_at' => now(),
            ]);
        }, 3);
    }

    public function delegate(User $actor, User $delegate, bool $enabled): void
    {
        abort_unless($this->policy->manageOrganization($actor), 403);
        $query = DB::table('market_contract_delegates');

        if ($enabled) {
            $this->require(RoleHierarchy::userAtLeast($delegate, 'commander'), 'Contract handoffs can only be delegated to Commander or higher.');
            $query->upsert(['user_id' => $delegate->id, 'granted_by' => $actor->id, 'created_at' => now()], ['user_id'], ['granted_by']);
        } else {
            $query->where('user_id', $delegate->id)->delete();
        }
    }

    public function activeClaim(object $contract): bool
    {
        return $contract->claimed_by && $contract->claim_until > now()->toDateTimeString();
    }

    private function canContribute(User $actor, object $contract): bool
    {
        // A deleted squadron must never turn a private contract into a public one.
        return $contract->squadron_name === null || ($contract->squadron_id !== null
            && $this->policy->representSquadron($actor, $contract->squadron_id));
    }

    private function require(bool $condition, string $message): void
    {
        if (! $condition) {
            throw ValidationException::withMessages(['marketplace' => $message]);
        }
    }
}
