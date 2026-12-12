<?php

namespace App\Policies;

use App\Domain\AccessControl\RoleHierarchy;
use App\Models\FeedbackSubmission;
use App\Models\Operation;
use App\Models\User;

class FeedbackSubmissionPolicy
{
    public function reviewableKinds(User $user): array
    {
        $user->loadMissing('roles:id,slug');
        $kinds = [];

        if ($user->roles->contains(fn ($role) => in_array($role->slug, ['director', 'tech_director'], true))) {
            $kinds[] = FeedbackSubmission::BUG;
            $kinds[] = FeedbackSubmission::WEBSITE_IDEA;
        }

        if (RoleHierarchy::userAtLeast($user, 'commander')) {
            $kinds[] = FeedbackSubmission::IDEA;
        }

        return $kinds;
    }

    public function view(User $user, FeedbackSubmission $feedback): bool
    {
        return (int) $feedback->author_id === (int) $user->id || $this->review($user, $feedback);
    }

    public function review(User $user, FeedbackSubmission $feedback): bool
    {
        return in_array($feedback->kind, $this->reviewableKinds($user), true);
    }

    public function convert(User $user, FeedbackSubmission $feedback): bool
    {
        return $feedback->kind === FeedbackSubmission::IDEA
            && $this->review($user, $feedback)
            && $user->can('create', Operation::class);
    }
}
