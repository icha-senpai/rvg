<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Validation\Rule;

class ReviewFeedbackRequest extends FormRequest
{
    public function authorize(): bool
    {
        return $this->user()->can('review', $this->route('feedback'));
    }

    public function rules(): array
    {
        return ['status' => ['required', Rule::in($this->route('feedback')->statusesForReview())]];
    }
}
