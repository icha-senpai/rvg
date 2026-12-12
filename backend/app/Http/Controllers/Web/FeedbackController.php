<?php

namespace App\Http\Controllers\Web;

use App\Http\Controllers\Controller;
use App\Http\Requests\ReviewFeedbackRequest;
use App\Http\Requests\StoreFeedbackReplyRequest;
use App\Http\Requests\StoreFeedbackRequest;
use App\Models\FeedbackSubmission;
use App\Services\FeedbackService;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;

class FeedbackController extends Controller
{
    public function __construct(private FeedbackService $feedback) {}

    public function index(Request $request)
    {
        return Inertia::render('Member/Feedback', $this->feedback->listing(
            $request->user(),
            (string) $request->string('view', 'mine'),
            (string) $request->string('kind'),
            (string) $request->string('status'),
        ));
    }

    public function store(StoreFeedbackRequest $request)
    {
        $feedback = $this->feedback->create($request->user(), $request->validated());

        return to_route('feedback.show', $feedback)->with('success', 'Feedback submitted.');
    }

    public function show(Request $request, FeedbackSubmission $feedback)
    {
        Gate::authorize('view', $feedback);

        return Inertia::render('Member/FeedbackThread', $this->feedback->thread($request->user(), $feedback));
    }

    public function reply(StoreFeedbackReplyRequest $request, FeedbackSubmission $feedback)
    {
        $feedback->replies()->create(['author_id' => $request->user()->id, ...$request->validated()]);

        return to_route('feedback.show', $feedback)->with('success', 'Reply posted.');
    }

    public function review(ReviewFeedbackRequest $request, FeedbackSubmission $feedback)
    {
        $feedback->update($request->validated());

        return to_route('feedback.show', $feedback)->with('success', 'Status updated.');
    }
}
