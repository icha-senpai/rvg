<?php

namespace App\Domain\Squadrons;

use App\Models\Squadron;
use App\Services\RichTextSanitizer;

/**
 * Handles squadron settings updates and sanitizes rich-text fields before they
 * are stored.
 *
 * HTML cleanup rules live in RichTextSanitizer so they are shared with other
 * rich-text fields such as archive entry bodies.
 */
class SquadronSettingsService
{
    public function __construct(
        protected RichTextSanitizer $sanitizer,
    ) {}

    /**
     * Update a squadron after normalizing any rich-text fields in the payload.
     */
    public function update(Squadron $squadron, array $data): Squadron
    {
        $data = $this->sanitizeSquadronRichText($data);
        $squadron->update($data);

        return $squadron->fresh();
    }

    /**
     * Dedicated wrapper used by settings-focused callers for readability.
     */
    public function updateSettings(Squadron $squadron, array $data): Squadron
    {
        return $this->update($squadron, $data);
    }

    /**
     * Sanitize only the squadron fields that intentionally allow rich text.
     */
    protected function sanitizeSquadronRichText(array $data): array
    {
        foreach (['description', 'recruitment_propaganda'] as $field) {
            if (! array_key_exists($field, $data)) {
                continue;
            }

            $data[$field] = $this->sanitizer->sanitize($data[$field]);
        }

        return $data;
    }
}
