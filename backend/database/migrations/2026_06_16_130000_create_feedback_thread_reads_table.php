<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('feedback_thread_reads', function (Blueprint $table) {
            $table->foreignId('user_id')->constrained()->cascadeOnDelete();
            $table->foreignId('feedback_submission_id')->constrained()->cascadeOnDelete();
            $table->unsignedBigInteger('last_read_reply_id');
            $table->primary(['user_id', 'feedback_submission_id']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('feedback_thread_reads');
    }
};
