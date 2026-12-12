<?php

namespace App\Services;

use App\Models\FeedbackSubmission;
use App\Models\User;
use App\Policies\FeedbackSubmissionPolicy;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;

class FeedbackService
{
    public function __construct(private FeedbackSubmissionPolicy $policy) {}

    public function listing(User $user, string $view, string $kind, string $status): array
    {
        $reviewKinds = $this->policy->reviewableKinds($user);
        $inbox = $view === 'inbox';
        abort_if($inbox && ($reviewKinds === [] || ($kind !== '' && ! in_array($kind, $reviewKinds, true))), 403);

        $query = FeedbackSubmission::query()
            ->when($inbox, fn ($query) => $query->whereIn('kind', $reviewKinds),
                fn ($query) => $query->where('author_id', $user->id))
            ->when(in_array($kind, FeedbackSubmission::KINDS, true), fn ($query) => $query->where('kind', $kind))
            ->when(in_array($status, FeedbackSubmission::STATUS_FILTERS, true),
                fn ($query) => $query->where('status', $status));

        return [
            'submissions' => $query->with('author:id,rsi_handle,name')->withCount('replies')
                ->withExists(['replies as has_unread_replies' => fn (Builder $replies) => $this->unreadReplies($replies, $user)])
                ->orderByDesc('updated_at')->orderByDesc('id')->paginate(15)->withQueryString()
                ->through(fn (FeedbackSubmission $feedback) => $this->summary($feedback)),
            'reviewKinds' => $reviewKinds,
            'statuses' => FeedbackSubmission::STATUS_FILTERS,
            'filters' => ['view' => $inbox ? 'inbox' : 'mine', 'kind' => $kind, 'status' => $status],
            'feedbackUrl' => route('feedback.index', absolute: false),
        ];
    }

    public function unreadIndicators(?User $user): array
    {
        $indicators = ['mine' => false, 'inbox' => false];

        if (! $user?->rsi_verified_at) {
            return $indicators;
        }

        $unread = FeedbackSubmission::query()
            ->whereHas('replies', fn (Builder $replies) => $this->unreadReplies($replies, $user));
        $reviewKinds = $this->policy->reviewableKinds($user);

        $indicators['mine'] = (clone $unread)->where('author_id', $user->id)->exists();

        if ($reviewKinds !== []) {
            $indicators['inbox'] = $unread->whereIn('kind', $reviewKinds)
                ->where(fn (Builder $query) => $query->whereNull('author_id')->orWhere('author_id', '!=', $user->id))
                ->exists();
        }

        return $indicators;
    }

    private function unreadReplies(Builder $replies, User $user): Builder
    {
        return $replies
            ->where(fn (Builder $authors) => $authors->whereNull('author_id')->orWhere('author_id', '!=', $user->id))
            ->whereRaw('feedback_replies.id > coalesce((select last_read_reply_id from feedback_thread_reads
                where user_id = ? and feedback_submission_id = feedback_replies.feedback_submission_id), 0)', [$user->id]);
    }

    private function markRepliesRead(User $user, FeedbackSubmission $feedback, int $latestReplyId): void
    {
        DB::table('feedback_thread_reads')->upsert([
            'user_id' => $user->id,
            'feedback_submission_id' => $feedback->id,
            'last_read_reply_id' => $latestReplyId,
        ], ['user_id', 'feedback_submission_id'], [
            // An older response from another tab must not move the read marker backward.
            'last_read_reply_id' => DB::raw('case when excluded.last_read_reply_id > feedback_thread_reads.last_read_reply_id
                then excluded.last_read_reply_id else feedback_thread_reads.last_read_reply_id end'),
        ]);
    }

    public function create(User $user, array $data): FeedbackSubmission
    {
        return FeedbackSubmission::create([
            ...Arr::only($data, ['kind', 'title', 'body']),
            'author_id' => $user->id,
            'details' => Arr::except($data, ['kind', 'title', 'body']),
        ]);
    }

    public function draftDefaults(FeedbackSubmission $feedback): array
    {
        return [
            'title' => $feedback->title,
            'extended_description' => $feedback->body,
            ...Arr::only($feedback->details, ['gameplay_type', 'start_location', 'operation_location', 'roles']),
        ];
    }

    public function thread(User $user, FeedbackSubmission $feedback): array
    {
        $feedback->load(['author:id,rsi_handle,name', 'operation:id,created_by,status,visibility']);
        $canReview = $this->policy->review($user, $feedback);
        $operation = $feedback->operation;
        $replies = $feedback->replies()->with('author:id,rsi_handle,name')->orderByDesc('id')->paginate(20);

        if ($replies->currentPage() === 1 && $latestReply = $replies->getCollection()->first()) {
            $this->markRepliesRead($user, $feedback, $latestReply->id);
        }

        return [
            'submission' => [
                ...$this->summary($feedback),
                'body' => $feedback->body,
                'details' => $feedback->details,
                'has_operation' => $operation !== null,
                'operation_url' => $canReview && $operation && $user->can('view', $operation)
                    ? ($operation->isDraft() && $user->can('update', $operation)
                        ? route('operations.index', ['edit' => $operation->id])
                        : route('operations.show', $operation))
                    : null,
            ],
            'replies' => $replies->through(fn ($reply) => [
                    'id' => $reply->id,
                    'author' => $this->displayName($reply->author),
                    'body' => $reply->body,
                    'created_at' => $reply->created_at->toIso8601String(),
                ]),
            'statusOptions' => $canReview ? $feedback->statusesForReview() : [],
            'links' => [
                'index' => route('feedback.index', absolute: false),
                'inbox' => $canReview ? route('feedback.index', ['view' => 'inbox', 'kind' => $feedback->kind], false) : null,
                'reply' => route('feedback.reply', $feedback, false),
                'review' => $canReview ? route('feedback.review', $feedback, false) : null,
                'draft' => ! $operation && $this->policy->convert($user, $feedback) ? route('feedback.draft', $feedback, false) : null,
            ],
        ];
    }

    private function summary(FeedbackSubmission $feedback): array
    {
        return [
            'id' => $feedback->id,
            'kind' => $feedback->kind,
            'title' => $feedback->title,
            'url' => route('feedback.show', $feedback, false),
            'status' => $feedback->status,
            'author' => $this->displayName($feedback->author),
            'updated_at' => $feedback->updated_at->toIso8601String(),
            'replies_count' => $feedback->replies_count,
            'has_unread_replies' => (bool) $feedback->has_unread_replies,
        ];
    }

    private function displayName(?User $user): string
    {
        return $user?->rsi_handle ?: ($user?->name ?: 'Former member');
    }
}
