<?php

namespace App\Domain\Operations\Actions;

use App\Domain\Operations\Enums\OperationStatus;
use App\Domain\Operations\Services\OperationService;
use App\Models\FeedbackSubmission;
use App\Models\Squadron;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;

class CreateOperationFromIdea
{
    public function __construct(private OperationService $operations) {}

    public function execute(FeedbackSubmission $feedback, array $data, ?Squadron $squadron): void
    {
        DB::transaction(function () use ($feedback, $data, $squadron) {
            $locked = FeedbackSubmission::query()->lockForUpdate()->findOrFail($feedback->id);

            if ($locked->operation_id) {
                return;
            }

            // Save and link atomically so another reviewer cannot create a second draft.
            $operation = $this->operations->create([
                ...Arr::except($data, ['squadron_id']),
                'status' => OperationStatus::Draft->value,
            ], $squadron);

            $locked->update(['operation_id' => $operation->id, 'status' => 'planned']);
        });
    }
}
