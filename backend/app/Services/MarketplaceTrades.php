<?php

namespace App\Services;

use App\Models\User;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

class MarketplaceTrades
{
    public function __construct(private MarketplaceCatalog $catalog) {}

    public function create(User $user, array $data): void
    {
        $data['item'] = $this->catalog->itemName($data['uex_item_id']);
        DB::table('market_trades')->insert([...$data, 'owner_id' => $user->id, 'created_at' => now(), 'updated_at' => now()]);
    }

    public function change(User $user, int $id, string $action, ?int $partnerId): void
    {
        DB::transaction(function () use ($user, $id, $action, $partnerId) {
            $query = DB::table('market_trades')->where('id', $id);
            $trade = $query->lockForUpdate()->firstOrFail();
            $owner = (int) $trade->owner_id === (int) $user->id;
            $partner = (int) $trade->partner_id === (int) $user->id;
            $participant = ($owner || $partner) && (int) $trade->partner_id === $partnerId;
            $confirmed = $trade->owner_confirmed_at || $trade->partner_confirmed_at;
            $expired = $trade->status === 'reserved' && ! $confirmed && $trade->reserved_until <= now()->toDateTimeString();
            $status = $expired ? 'open' : $trade->status;

            $changes = match ($action) {
                'reserve' => ! $owner && $trade->owner_id && $status === 'open' ? [
                    'status' => 'reserved', 'partner_id' => $user->id, 'reserved_until' => now()->addHours(24),
                ] : null,
                'release' => $participant && ! $confirmed && $status === 'reserved'
                    ? ['status' => 'open', 'partner_id' => null, 'reserved_until' => null] : null,
                'cancel' => $owner && $status === 'open' ? [
                    'status' => 'cancelled', 'partner_id' => null, 'reserved_until' => null,
                ] : null,
                'confirm' => $participant && $status === 'reserved'
                    && $trade->owner_id && $trade->partner_id
                    ? $this->confirmation($trade, $owner) : null,
            };

            if ($changes === null) {
                throw ValidationException::withMessages(['marketplace' => 'This trade is no longer available for that action.']);
            }

            $query->update([...$changes, 'updated_at' => now()]);
        }, 3);
    }

    private function confirmation(object $trade, bool $owner): array
    {
        $field = $owner ? 'owner_confirmed_at' : 'partner_confirmed_at';
        $counterparty = $owner ? 'partner_confirmed_at' : 'owner_confirmed_at';

        return [
            $field => $trade->{$field} ?? now(),
            'status' => $trade->{$counterparty} ? 'completed' : $trade->status,
        ];
    }
}
