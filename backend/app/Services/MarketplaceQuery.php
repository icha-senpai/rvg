<?php

namespace App\Services;

use App\Models\Squadron;
use App\Models\User;
use App\Policies\MarketplacePolicy;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\DB;

class MarketplaceQuery
{
    public function __construct(private MarketplacePolicy $policy, private MarketplaceTokens $tokens) {}

    public function page(User $user, string $tab, string $view, string $kind, string $search): array
    {
        $manage = $this->policy->manageOrganization($user);
        $fulfill = $this->policy->fulfillContracts($user);
        $view = in_array($view, ['browse', 'mine', 'staff'], true) ? $view : 'browse';
        $staff = $tab === 'contracts' ? $fulfill : $manage;
        abort_if($view === 'staff' && ($tab === 'open' || ! $staff), 403);

        $query = match ($tab.'/'.$view) {
            'open/mine' => $this->trades()->where(fn (Builder $query) => $query
                ->where('owner_id', $user->id)->orWhere(fn (Builder $query) => $query
                    ->where('partner_id', $user->id)->where(fn (Builder $query) => $query
                        ->where('reserved_until', '>', now())->orWhereNotNull('owner_confirmed_at')
                        ->orWhereNotNull('partner_confirmed_at')))),
            'open/browse' => $this->trades()->select('market_trades.id', 'owner_id', 'kind', 'item', 'notes', 'quantity', 'unit_price')
                ->selectRaw("coalesce(owner.rsi_handle, owner.name) as owner_name, 'open' as status")->whereNotNull('owner_id')
                ->where(fn (Builder $query) => $query->where('market_trades.status', 'open')
                    ->orWhere(fn (Builder $query) => $query->where('market_trades.status', 'reserved')
                        ->where('reserved_until', '<=', now())->whereNull('owner_confirmed_at')->whereNull('partner_confirmed_at'))),
            'shop/mine' => $this->orders()->where('market_orders.user_id', $user->id),
            'shop/staff' => $this->orders()->whereIn('market_orders.status', ['reserved', 'paused']),
            'shop/browse' => DB::table('market_stock')->when(! $manage, fn (Builder $query) => $query->where('listed', true)->where('available', '>', 0)),
            'contracts/mine' => $this->turnIns()->where('market_turn_ins.user_id', $user->id)
                ->where(fn (Builder $query) => $query->whereNull('market_contracts.squadron_name')
                    ->orWhereIn('market_contracts.squadron_id', $this->policy->squadronIds($user))),
            'contracts/staff' => $this->turnIns()->where(fn (Builder $query) => $query->where('market_turn_ins.status', 'pending')
                ->orWhere(fn (Builder $query) => $query->where('market_turn_ins.status', 'accepted')
                    ->whereNotNull('market_contracts.reward_stock_id')->whereNull('market_turn_ins.reward_delivered_at'))),
            'contracts/browse' => $this->contracts($user, $fulfill, $manage),
        };

        if ($tab === 'open' && in_array($kind, ['wanted', 'sale'], true)) {
            $query->where('kind', $kind);
        }

        if ($search !== '') {
            $field = match ($tab) {
                'contracts' => 'market_contracts.title',
                'shop' => 'market_stock.item',
                default => 'market_trades.item',
            };
            $literal = str_replace(['!', '%', '_'], ['!!', '!%', '!_'], mb_strtolower($search));
            $query->whereRaw("lower($field) like ? escape '!'", ["%$literal%"]);
        }

        $rows = $query->orderByDesc(match (true) {
            $tab === 'shop' && $view !== 'browse' => 'market_orders.id',
            $tab === 'contracts' && $view !== 'browse' => 'market_turn_ins.id',
            $tab === 'contracts' => 'market_contracts.id',
            default => $tab === 'open' ? 'market_trades.id' : 'market_stock.id',
        })->paginate(12)->withQueryString();

        return [
            'rows' => $rows,
            'filters' => ['tab' => $tab, 'view' => $view, 'kind' => $kind, 'q' => $search],
            'canManage' => $manage,
            'canFulfill' => $fulfill,
            'viewerId' => (int) $user->id,
            'commandSquadrons' => $tab === 'contracts' ? $this->policy->squadronIds($user, true) : [],
            'balance' => $tab === 'shop' ? $this->tokens->balance($user->id) : null,
            'tokenHistory' => $tab === 'shop' && $view === 'mine' ? DB::table('market_token_entries')
                ->where('user_id', $user->id)->select('id', 'source', 'amount', 'created_at', 'note')->latest('id')->limit(15)->get() : [],
            'squadrons' => $manage && $tab === 'contracts' ? Squadron::query()->active()->orderBy('name')->get(['id', 'name']) : [],
            'rewardStock' => $manage && $tab === 'contracts' ? DB::table('market_stock')->where('available', '>', 0)
                ->orderBy('item')->get(['id', 'item', 'available']) : [],
            'members' => $manage && ($tab === 'shop' || $tab === 'contracts') ? $this->members()->get() : [],
            'delegates' => $manage && $tab === 'contracts' ? DB::table('market_contract_delegates')->pluck('user_id') : [],
        ];
    }

    public function history(User $user, string $kind, int $id): array
    {
        $row = match ($kind) {
            'trade' => $this->trades()->where('market_trades.id', $id)->firstOrFail(),
            'order' => $this->orders()->where('market_orders.id', $id)->firstOrFail(),
            'turn-in' => $this->turnIns()->where('market_turn_ins.id', $id)->firstOrFail(),
        };

        $mine = (int) ($row->user_id ?? $row->owner_id) === (int) $user->id;
        $allowed = match ($kind) {
            'trade' => $mine || (int) $row->partner_id === (int) $user->id,
            'order' => $mine || $this->policy->manageOrganization($user),
            'turn-in' => $this->policy->fulfillContracts($user) || ($mine && ($row->squadron_name === null
                || in_array((int) $row->squadron_id, $this->policy->squadronIds($user), true))),
        };
        abort_unless($allowed, 404);

        return compact('row', 'kind');
    }

    private function trades(): Builder
    {
        return DB::table('market_trades')->leftJoin('users as owner', 'owner.id', '=', 'market_trades.owner_id')
            ->leftJoin('users as partner', 'partner.id', '=', 'market_trades.partner_id')
            ->select('market_trades.*')->selectRaw('coalesce(owner.rsi_handle, owner.name) as owner_name, coalesce(partner.rsi_handle, partner.name) as partner_name');
    }

    private function orders(): Builder
    {
        return DB::table('market_orders')->join('market_stock', 'market_stock.id', '=', 'market_orders.stock_id')
            ->join('users', 'users.id', '=', 'market_orders.user_id')
            ->select('market_orders.*', 'market_stock.item')->selectRaw('coalesce(users.rsi_handle, users.name) as member_name');
    }

    private function contracts(User $user, bool $fulfill, bool $manage): Builder
    {
        return DB::table('market_contracts')
            ->leftJoin('market_stock', 'market_stock.id', '=', 'market_contracts.reward_stock_id')
            ->select('market_contracts.*', 'market_stock.item as reward_item')
            ->when(! $fulfill, fn (Builder $query) => $query->where(fn (Builder $query) => $query->whereNull('market_contracts.squadron_name')
                ->orWhereIn('market_contracts.squadron_id', $this->policy->squadronIds($user))))
            ->when(! $manage, fn (Builder $query) => $query->where('market_contracts.status', 'open'))
            ->selectSub(DB::table('market_turn_ins')->whereColumn('contract_id', 'market_contracts.id')
                ->where('user_id', $user->id)->where('status', 'pending')->selectRaw('count(*)'), 'my_pending')
            ->selectSub(DB::table('market_turn_ins')->whereColumn('contract_id', 'market_contracts.id')
                ->where('status', 'pending')->selectRaw('count(*)'), 'pending_count');
    }

    private function turnIns(): Builder
    {
        return DB::table('market_turn_ins')->join('market_contracts', 'market_contracts.id', '=', 'market_turn_ins.contract_id')
            ->leftJoin('market_stock', 'market_stock.id', '=', 'market_contracts.reward_stock_id')
            ->join('users', 'users.id', '=', 'market_turn_ins.user_id')
            ->select('market_turn_ins.*', 'market_contracts.title', 'market_contracts.requirement', 'market_contracts.mode',
                'market_contracts.token_rate', 'market_contracts.item_rate', 'market_contracts.status as contract_status',
                'market_contracts.squadron_id', 'market_contracts.squadron_name', 'market_stock.item as reward_item')
            ->selectRaw('market_contracts.target - market_contracts.accepted as remaining, coalesce(users.rsi_handle, users.name) as member_name');
    }

    private function members(): Builder
    {
        return DB::table('users')->whereNotNull('rsi_verified_at')
            ->select('id')->selectRaw('coalesce(rsi_handle, name) as name')->orderBy('name');
    }
}
