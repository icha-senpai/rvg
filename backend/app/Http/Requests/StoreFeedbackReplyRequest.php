<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class StoreFeedbackReplyRequest extends FormRequest
{
    public function authorize(): bool
    {
        return $this->user()->can('view', $this->route('feedback'));
    }

    public function rules(): array
    {
        return ['body' => ['required', 'string', 'max:5000']];
    }
}
