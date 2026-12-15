<?php

namespace App\Services;

use App\Models\User;
use App\Policies\MarketplacePolicy;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

class MarketplaceShop
{
    public function __construct(
        private MarketplacePolicy $policy,
        private MarketplaceTokens $tokens,
        private MarketplaceCatalog $catalog,
    ) {}

    public function stock(User $actor, array $data, ?int $id = null): void
    {
        abort_unless($this->policy->manageOrganization($actor), 403);

        if ($id === null) {
            $data['item'] = $this->catalog->itemName($data['uex_item_id']);
            DB::table('market_stock')->insert([...$data, 'created_at' => now(), 'updated_at' => now()]);

            return;
        }

        DB::transaction(function () use ($id, $data) {
            $query = DB::table('market_stock')->where('id', $id);
            $stock = $query->lockForUpdate()->firstOrFail();
            $itemId = (int) ($data['uex_item_id'] ?? 0);
            unset($data['uex_item_id']);

            if ($itemId && $itemId !== (int) $stock->uex_item_id) {
                $name = $this->catalog->itemName($itemId);
                $changesItem = $stock->uex_item_id !== null || $name !== $stock->item;
                if ($changesItem && (
                    DB::table('market_orders')->where('stock_id', $id)->exists()
                    || DB::table('market_contracts')->where('reward_stock_id', $id)->exists()
                )) {
                    throw ValidationException::withMessages(['marketplace' => 'Stock with existing orders or contract rewards cannot be switched to another item. Add a separate listing instead.']);
                }
                $data['uex_item_id'] = $itemId;
                $data['item'] = $name;
            }
            $query->update([...$data, 'updated_at' => now()]);
        }, 3);
    }

    public function order(User $user, int $id, int $quantity, int $quotedPrice): void
    {
        DB::transaction(function () use ($user, $id, $quantity, $quotedPrice) {
            $stock = DB::table('market_stock')->where('id', $id)->lockForUpdate()->firstOrFail();

            if (! $stock->listed || $stock->available < $quantity || (int) $stock->price !== $quotedPrice) {
                throw ValidationException::withMessages(['marketplace' => 'Stock or price changed. Review the current listing before ordering.']);
            }

            $orderId = DB::table('market_orders')->insertGetId([
                'user_id' => $user->id, 'stock_id' => $id, 'quantity' => $quantity,
                'unit_price' => $stock->price, 'created_at' => now(), 'updated_at' => now(),
            ]);
            $this->tokens->record($user->id, -$quantity * $stock->price, 'order_hold', $orderId, $user->id);
            DB::table('market_stock')->where('id', $id)->decrement('available', $quantity, ['updated_at' => now()]);
        }, 3);
    }

    public function resolve(User $actor, int $id, string $action): void
    {
        abort_unless($this->policy->manageOrganization($actor), 403);

        DB::transaction(function () use ($actor, $id, $action) {
            $query = DB::table('market_orders')->where('id', $id);
            $order = $query->lockForUpdate()->firstOrFail();

            $allowed = match ($action) {
                'resume' => $order->status === 'paused',
                'cancel' => in_array($order->status, ['reserved', 'paused'], true),
                'fulfill' => $order->status === 'reserved',
            };
            if (! $allowed) {
                throw ValidationException::withMessages(['marketplace' => 'This order is not in the right state for that action.']);
            }

            if ($action === 'cancel') {
                DB::table('market_stock')->where('id', $order->stock_id)
                    ->increment('available', $order->quantity, ['updated_at' => now()]);
                $this->tokens->record($order->user_id, $order->quantity * $order->unit_price, 'order_release', $id, $actor->id);
            }

            $query->update([
                'status' => match ($action) {
                    'cancel' => 'cancelled', 'resume' => 'reserved', 'fulfill' => 'fulfilled',
                },
                'handled_by' => $actor->id, 'updated_at' => now(),
            ]);
        }, 3);
    }

    public function adjust(User $actor, int $userId, int $amount, string $reason): void
    {
        abort_unless($this->policy->manageOrganization($actor), 403);
        DB::transaction(fn () => $this->tokens->record($userId, $amount, 'adjustment', null, $actor->id, $reason), 3);
    }

    public function pauseForWipe(User $actor): void
    {
        abort_unless($this->policy->manageOrganization($actor), 403);
        DB::transaction(function () {
            DB::table('market_trades')->whereIn('status', ['open', 'reserved'])
                ->whereNull('owner_confirmed_at')->whereNull('partner_confirmed_at')
                ->update(['status' => 'cancelled', 'updated_at' => now()]);
            DB::table('market_contracts')->where('status', 'open')->update(['status' => 'paused', 'updated_at' => now()]);
            DB::table('market_stock')->where('listed', true)->update(['listed' => false, 'updated_at' => now()]);
            DB::table('market_orders')->where('status', 'reserved')->update(['status' => 'paused', 'updated_at' => now()]);
        }, 3);
    }
}
