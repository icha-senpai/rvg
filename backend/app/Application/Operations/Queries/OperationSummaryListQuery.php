<?php

namespace App\Application\Operations\Queries;

use App\Application\Operations\Presenters\OperationPresenter;
use App\Domain\Operations\Enums\OperationStatus;
use App\Models\Operation;
use App\Models\User;

/**
 * Builds the summarized operation list used by the dashboard and API index.
 */
class OperationSummaryListQuery
{
    public function paginate(string $status = 'active', string $search = '', int $perPage = 12, ?User $viewer = null)
    {
        return $this->paginateList($status, $search, $perPage, false, $viewer);
    }

    public function paginateDashboard(string $status, string $search, int $perPage, ?User $viewer = null): array
    {
        return $this->paginateList($status, $search, $perPage, true, $viewer);
    }

    protected function paginateList(string $status, string $search, int $perPage, bool $prioritizeActive, ?User $viewer): array
    {
        [$status, $search] = $this->normalizeFilters($status, $search);
        $now = now();
        $query = $this->buildQuery($status, $search);

        if ($viewer) {
            $query->withoutPrivateIdeaDrafts($viewer);
        }

        if ($prioritizeActive) {
            $query->orderByRaw('CASE WHEN status = ? THEN 0 WHEN status = ? AND starts_at >= ? THEN 1 WHEN status = ? THEN 2 ELSE 3 END', [
                OperationStatus::InProgress->value,
                OperationStatus::Published->value,
                $now,
                OperationStatus::Published->value,
            ]);
        }

        $operations = $query
            ->orderByRaw('CASE WHEN starts_at IS NULL THEN 2 WHEN starts_at >= ? THEN 0 ELSE 1 END', [$now])
            ->orderByRaw('CASE WHEN starts_at >= ? THEN starts_at END ASC', [$now])
            ->orderByRaw('CASE WHEN starts_at < ? THEN starts_at END DESC', [$now])
            ->paginate($perPage)
            ->withQueryString();

        $page = $operations->getCollection();
        // Legacy selected squadron names are not an Eloquent relation; resolve them once per page.
        $selectedSquadrons = OperationPresenter::selectedSquadronsByName(
            $page->flatMap(fn (Operation $operation) => OperationPresenter::selectedSquadronNames($operation)->all())
        );
        $operations->setCollection($page->map(function (Operation $operation) use ($selectedSquadrons, $prioritizeActive, $viewer) {
            $summary = OperationPresenter::make($operation)->summary($selectedSquadrons);

            if ($prioritizeActive && $viewer) {
                $summary['can_run'] = ($operation->isPublished() || $operation->isInProgress())
                    && $viewer->can('manage', $operation);
            }

            return $summary;
        }));

        return [
            $operations,
            [
                'status' => $status,
                'search' => $search,
            ],
        ];
    }

    protected function normalizeFilters(string $status, string $search): array
    {
        $status = (string) $status;
        $search = trim((string) $search);

        $allowedStatuses = array_merge(['active', 'all'], OperationStatus::values());

        if (! in_array($status, $allowedStatuses, true)) {
            $status = 'active';
        }

        return [$status, $search];
    }

    protected function buildQuery(string $status, string $search)
    {
        $query = Operation::query()
            ->with(['squadron.leader', 'squadron.emblem', 'creator.roles']);

        if ($status === 'active') {
            $query->whereIn('status', [
                OperationStatus::Published->value,
                OperationStatus::InProgress->value,
            ]);
        } elseif ($status !== 'all') {
            $query->where('status', $status);
        }

        if ($search !== '') {
            $searchId = null;
            if (preg_match('/^#?(\d+)$/', $search, $matches)) {
                $searchId = (int) $matches[1];
            }

            $query->where(function ($nestedQuery) use ($search, $searchId) {
                $nestedQuery->where('title', 'like', "%{$search}%")
                    ->orWhere('description', 'like', "%{$search}%");

                $nestedQuery->orWhereHas('squadron', function ($squadronQuery) use ($search) {
                    $squadronQuery->where('name', 'like', "%{$search}%");
                });

                $nestedQuery->orWhereHas('creator', function ($creatorQuery) use ($search) {
                    $creatorQuery->where('rsi_handle', 'like', "%{$search}%");
                });

                if ($searchId !== null) {
                    $nestedQuery->orWhere('id', $searchId);
                }
            });
        }

        return $query;
    }
}
