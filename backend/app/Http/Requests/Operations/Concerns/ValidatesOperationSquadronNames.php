<?php

namespace App\Http\Requests\Operations\Concerns;

use App\Domain\AccessControl\AccessService;
use App\Models\Squadron;
use Illuminate\Support\Collection;
use Illuminate\Validation\Validator;

trait ValidatesOperationSquadronNames
{
    /**
     * Reject squadron names that are unknown or that the author has no command authority over.
     *
     * @param  array<int, int>  $preapprovedSquadronIds
     * @param  array<int, string>  $preapprovedNames
     */
    protected function validateOperationSquadronNames(
        Validator $validator,
        array $preapprovedSquadronIds = [],
        array $preapprovedNames = []
    ): void {
        if ($validator->errors()->has('squadron_name') || ! $this->has('squadron_name')) {
            return;
        }

        $value = $this->input('squadron_name');

        if (! is_string($value)) {
            return;
        }

        $preapprovedNames = self::splitSquadronNames(implode(',', $preapprovedNames))->all();

        $names = self::splitSquadronNames($value)
            ->reject(fn (string $name) => in_array($name, $preapprovedNames, true))
            ->values();

        if ($names->isEmpty()) {
            return;
        }

        $user = $this->user();
        $access = app(AccessService::class);

        $squadronsByName = Squadron::query()
            ->whereIn('name', $names->all())
            ->get()
            ->groupBy('name');

        foreach ($names as $name) {
            $matches = $squadronsByName->get($name);

            if (! $matches || $matches->isEmpty()) {
                $validator->errors()->add('squadron_name', "Unknown squadron: {$name}.");

                continue;
            }

            $authorized = $user && $matches->every(
                fn (Squadron $squadron) => in_array((int) $squadron->id, $preapprovedSquadronIds, true)
                    || $access->canAssignOperationSquadron($user, $squadron)
            );

            if (! $authorized) {
                $validator->errors()->add(
                    'squadron_name',
                    "You do not have command authority to add {$name} to this operation."
                );
            }
        }
    }

    protected static function splitSquadronNames(string $value): Collection
    {
        return collect(explode(',', $value))
            ->map(fn (string $name) => trim($name))
            ->filter()
            ->uniqueStrict()
            ->values();
    }
}
