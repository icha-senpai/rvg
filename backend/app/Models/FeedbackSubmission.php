<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

class FeedbackSubmission extends Model
{
    public const BUG = 'bug_report';
    public const IDEA = 'operation_idea';
    public const WEBSITE_IDEA = 'website_idea';
    public const KINDS = [self::BUG, self::IDEA, self::WEBSITE_IDEA];
    public const REVIEW_STATUSES = ['submitted', 'under_review', 'closed'];
    public const STATUS_FILTERS = [...self::REVIEW_STATUSES, 'planned', 'resolved', 'implemented'];

    protected $fillable = ['author_id', 'kind', 'status', 'title', 'body', 'details', 'operation_id'];

    protected function casts(): array
    {
        return ['details' => 'array'];
    }

    public function statusesForReview(): array
    {
        return match ($this->kind) {
            self::BUG => [...self::REVIEW_STATUSES, 'resolved'],
            self::WEBSITE_IDEA => [...self::REVIEW_STATUSES, 'planned', 'implemented'],
            default => [...self::REVIEW_STATUSES, 'planned'],
        };
    }

    public function author(): BelongsTo
    {
        return $this->belongsTo(User::class, 'author_id');
    }

    public function replies(): HasMany
    {
        return $this->hasMany(FeedbackReply::class);
    }

    public function operation(): BelongsTo
    {
        return $this->belongsTo(Operation::class);
    }
}
