<?php

namespace App\Services;

use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

class MarketplaceTokens
{
    public function balance(int $userId): int
    {
        return (int) DB::table('market_token_entries')->where('user_id', $userId)->sum('amount');
    }

    // Call inside the same transaction as the order, turn-in, or operation payout.
    public function record(int $userId, int $amount, string $source, ?int $sourceId, int $actorId, ?string $note = null): void
    {
        DB::table('users')->where('id', $userId)->lockForUpdate()->firstOrFail();

        if ($amount < 0 && $this->balance($userId) < -$amount) {
            throw ValidationException::withMessages(['marketplace' => 'There are not enough available Activity Tokens.']);
        }

        DB::table('market_token_entries')->insert([
            'user_id' => $userId, 'actor_id' => $actorId, 'source' => $source,
            'source_id' => $sourceId, 'amount' => $amount, 'note' => $note, 'created_at' => now(),
        ]);
    }
}
