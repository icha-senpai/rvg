<?php

namespace App\Http\Requests\Operations;

use App\Models\Operation;
use App\Models\Squadron;
use Illuminate\Support\Facades\File;
use Illuminate\Validation\Rule;

class OperationIdeaDraftRequest extends OperationStoreRequest
{
    private ?Squadron $resolvedSquadron = null;

    public function authorize(): bool
    {
        return $this->user()->can('convert', $this->route('feedback'));
    }

    protected function prepareForValidation(): void
    {
        parent::prepareForValidation();
        $this->merge(['status' => 'draft']);
    }

    public function rules(): array
    {
        return [
            ...parent::rules(),
            'start_location' => ['required', 'string', Rule::in(File::json(resource_path('js/operationRallyPoints.json')))],
            'squadron_id' => 'nullable|integer|exists:squadrons,id',
        ];
    }

    public function messages(): array
    {
        return [
            'start_location.required' => 'Choose a rally point from the list.',
            'start_location.in' => 'Choose a rally point from the list.',
        ];
    }

    protected function passedValidation(): void
    {
        if ($this->filled('squadron_id')) {
            $this->resolvedSquadron = Squadron::findOrFail($this->validated('squadron_id'));
            abort_unless($this->user()->can('create', [Operation::class, $this->resolvedSquadron]), 403);
        }
    }

    public function squadron(): ?Squadron
    {
        return $this->resolvedSquadron;
    }
}
