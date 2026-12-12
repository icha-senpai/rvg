<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('feedback_submissions', function (Blueprint $table) {
            $table->id();
            $table->foreignId('author_id')->nullable()->constrained('users')->nullOnDelete();
            $table->string('kind', 24);
            $table->string('status', 24)->default('submitted');
            $table->string('title', 255);
            $table->text('body');
            $table->json('details');
            $table->foreignId('operation_id')->nullable()->unique()->constrained()->nullOnDelete();
            $table->timestamps();
            $table->index(['author_id', 'updated_at']);
            $table->index(['kind', 'status', 'updated_at']);
        });

        Schema::create('feedback_replies', function (Blueprint $table) {
            $table->id();
            $table->foreignId('feedback_submission_id')->constrained()->cascadeOnDelete();
            $table->foreignId('author_id')->nullable()->constrained('users')->nullOnDelete();
            $table->text('body');
            $table->timestamps();
            $table->index(['feedback_submission_id', 'id']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('feedback_replies');
        Schema::dropIfExists('feedback_submissions');
    }
};
