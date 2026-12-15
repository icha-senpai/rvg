<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

return new class extends Migration
{
    public function up(): void
    {
        DB::table('market_trades')->where('status', 'disputed')->update(['status' => 'reserved']);
    }

    public function down(): void
    {
        // A reservation no longer records whether either player used the old flag.
    }
};
