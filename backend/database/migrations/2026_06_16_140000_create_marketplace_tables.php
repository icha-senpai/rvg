<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('market_trades', function (Blueprint $table) {
            $table->id();
            $table->foreignId('owner_id')->nullable()->constrained('users')->nullOnDelete();
            $table->foreignId('partner_id')->nullable()->constrained('users')->nullOnDelete();
            $table->string('kind', 8);
            $table->string('item', 160);
            $table->text('notes')->nullable();
            $table->unsignedInteger('quantity');
            $table->unsignedBigInteger('unit_price');
            $table->string('status', 16)->default('open')->index();
            $table->timestamp('reserved_until')->nullable();
            $table->timestamp('owner_confirmed_at')->nullable();
            $table->timestamp('partner_confirmed_at')->nullable();
            $table->timestamps();
            $table->index(['owner_id', 'id']);
            $table->index(['partner_id', 'id']);
        });

        Schema::create('market_stock', function (Blueprint $table) {
            $table->id();
            $table->string('item', 160);
            $table->text('notes')->nullable();
            $table->unsignedInteger('available');
            $table->unsignedInteger('price');
            $table->boolean('listed')->default(true);
            $table->timestamps();
        });

        Schema::create('market_orders', function (Blueprint $table) {
            $table->id();
            $table->foreignId('user_id')->constrained()->restrictOnDelete();
            $table->foreignId('stock_id')->constrained('market_stock')->restrictOnDelete();
            $table->unsignedInteger('quantity');
            $table->unsignedInteger('unit_price');
            $table->string('status', 16)->default('reserved')->index();
            $table->foreignId('handled_by')->nullable()->constrained('users')->nullOnDelete();
            $table->timestamps();
            $table->index(['user_id', 'id']);
        });

        Schema::create('market_contracts', function (Blueprint $table) {
            $table->id();
            $table->string('title', 160);
            $table->text('instructions');
            $table->string('requirement', 160);
            $table->string('mode', 12);
            $table->foreignId('squadron_id')->nullable()->constrained()->nullOnDelete();
            $table->string('squadron_name', 255)->nullable();
            $table->unsignedInteger('target');
            $table->unsignedInteger('accepted')->default(0);
            $table->unsignedInteger('token_rate')->default(0);
            $table->foreignId('reward_stock_id')->nullable()->constrained('market_stock')->restrictOnDelete();
            $table->unsignedInteger('item_rate')->default(0);
            $table->foreignId('claimed_by')->nullable()->constrained('users')->nullOnDelete();
            $table->timestamp('claim_until')->nullable();
            $table->string('status', 16)->default('open')->index();
            $table->timestamps();
            $table->index(['squadron_id', 'status']);
        });

        Schema::create('market_turn_ins', function (Blueprint $table) {
            $table->id();
            $table->foreignId('contract_id')->constrained('market_contracts')->restrictOnDelete();
            $table->foreignId('user_id')->constrained()->restrictOnDelete();
            $table->unsignedInteger('quantity');
            $table->unsignedInteger('quantity_accepted')->default(0);
            $table->text('notes')->nullable();
            $table->string('status', 16)->default('pending')->index();
            $table->foreignId('handled_by')->nullable()->constrained('users')->nullOnDelete();
            $table->timestamp('reward_delivered_at')->nullable();
            $table->timestamps();
            $table->index(['contract_id', 'status']);
            $table->index(['user_id', 'id']);
        });

        Schema::create('market_token_entries', function (Blueprint $table) {
            $table->id();
            $table->foreignId('user_id')->constrained()->restrictOnDelete();
            $table->foreignId('actor_id')->nullable()->constrained('users')->nullOnDelete();
            $table->string('source', 24);
            $table->unsignedBigInteger('source_id')->nullable();
            $table->bigInteger('amount');
            $table->string('note', 255)->nullable();
            $table->timestamp('created_at');
            $table->unique(['user_id', 'source', 'source_id']);
        });

        Schema::create('market_operation_rewards', function (Blueprint $table) {
            $table->foreignId('operation_id')->primary()->constrained()->cascadeOnDelete();
            $table->unsignedInteger('amount');
            $table->foreignId('proposed_by')->nullable()->constrained('users')->nullOnDelete();
            $table->foreignId('approved_by')->nullable()->constrained('users')->nullOnDelete();
            $table->timestamp('approved_at')->nullable();
            $table->timestamp('paid_at')->nullable();
            $table->timestamps();
        });

        Schema::create('market_contract_delegates', function (Blueprint $table) {
            $table->foreignId('user_id')->primary()->constrained()->cascadeOnDelete();
            $table->foreignId('granted_by')->nullable()->constrained('users')->nullOnDelete();
            $table->timestamp('created_at');
        });
    }

    public function down(): void
    {
        foreach (['market_contract_delegates', 'market_operation_rewards', 'market_token_entries', 'market_turn_ins',
            'market_contracts', 'market_orders', 'market_stock', 'market_trades'] as $table) {
            Schema::dropIfExists($table);
        }
    }
};
