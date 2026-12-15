<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        foreach (['market_trades', 'market_stock'] as $table) {
            Schema::table($table, function (Blueprint $table) {
                // Synced catalog records can disappear; listings keep their saved item names.
                $table->unsignedBigInteger('uex_item_id')->nullable();
            });
        }
    }

    public function down(): void
    {
        foreach (['market_trades', 'market_stock'] as $table) {
            Schema::table($table, fn (Blueprint $table) => $table->dropColumn('uex_item_id'));
        }
    }
};
