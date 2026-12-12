<?php

namespace App\Http\Requests;

use App\Models\FeedbackSubmission;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Support\Facades\File;
use Illuminate\Validation\Rule;

class StoreFeedbackRequest extends FormRequest
{
    public function rules(): array
    {
        return [
            'kind' => ['required', Rule::in(FeedbackSubmission::KINDS)],
            'title' => ['required', 'string', 'max:255'],
            'body' => ['required', 'string', 'max:5000'],
            'steps' => ['exclude_unless:kind,bug_report', 'nullable', 'string', 'max:5000'],
            'expected' => ['exclude_unless:kind,bug_report', 'nullable', 'string', 'max:2000'],
            'page' => ['exclude_unless:kind,bug_report,website_idea', 'nullable', 'string', 'max:2048'],
            'benefit' => ['exclude_unless:kind,website_idea', 'nullable', 'string', 'max:2000'],
            'gameplay_type' => ['exclude_unless:kind,operation_idea', 'nullable', 'string', 'max:255'],
            'start_location' => ['exclude_unless:kind,operation_idea', 'required', 'string', Rule::in(File::json(resource_path('js/operationRallyPoints.json')))],
            'operation_location' => ['exclude_unless:kind,operation_idea', 'nullable', 'string', 'max:2000'],
            'roles' => ['exclude_unless:kind,operation_idea', 'nullable', 'array', 'max:20'],
            'roles.*' => ['array:role_display_name,capacity'],
            'roles.*.role_display_name' => ['required', 'string', 'max:255', 'regex:/\S/', 'distinct:ignore_case'],
            'roles.*.capacity' => ['required', 'integer', 'min:1', 'max:1000'],
        ];
    }

    public function messages(): array
    {
        return [
            'start_location.required' => 'Choose a rally point from the list.',
            'start_location.in' => 'Choose a rally point from the list.',
        ];
    }
}
