<?php

namespace App\Http\Requests;

use App\Services\MarketplaceOperationRewards;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Validation\Rule;

class MarketplaceRequest extends FormRequest
{
    public function rules(): array
    {
        $quantity = ['required', 'integer', 'between:1,100000'];
        $name = ['required', 'string', 'max:160'];
        $catalogItem = ['integer', 'min:1'];
        $notes = ['nullable', 'string', 'max:2000'];
        $action = 'required';

        return match ($this->route()->getName()) {
            'marketplace.trade.create' => [
                'kind' => 'required|in:sale,wanted', 'uex_item_id' => ['required', ...$catalogItem], 'notes' => $notes,
                'quantity' => $quantity, 'unit_price' => 'required|integer|between:1,1000000000000',
            ],
            'marketplace.trade.change' => [
                'action' => "$action|in:reserve,release,cancel,confirm",
                'partner_id' => 'required_if:action,release,confirm|nullable|integer',
            ],
            'marketplace.stock.create', 'marketplace.stock.update' => [
                'uex_item_id' => [$this->routeIs('marketplace.stock.create') ? 'required' : 'nullable', ...$catalogItem],
                'notes' => $notes, 'available' => 'required|integer|between:0,100000',
                'price' => 'required|integer|between:1,100000', 'listed' => 'required|boolean',
            ],
            'marketplace.order.create' => ['quantity' => $quantity, 'quoted_price' => $quantity],
            'marketplace.order.resolve' => ['action' => "$action|in:fulfill,cancel,resume"],
            'marketplace.contract.create' => [
                'title' => $name, 'requirement' => $name, 'instructions' => 'required|string|max:4000',
                'target' => $quantity, 'mode' => 'required|in:whole,partial',
                'squadron_id' => ['nullable', Rule::exists('squadrons', 'id')->where('status', 'active')],
                'token_rate' => 'required|integer|between:0,100000',
                'reward_stock_id' => 'nullable|required_with:item_rate|integer|exists:market_stock,id',
                'item_rate' => 'nullable|required_with:reward_stock_id|integer|between:1,100000',
            ],
            'marketplace.contract.change' => ['action' => "$action|in:claim,release,pause,resume,close"],
            'marketplace.turn-in.create' => ['quantity' => $quantity, 'notes' => $notes],
            'marketplace.turn-in.review' => [
                'action' => "$action|in:accept,reject,deliver",
                'accepted' => 'required_if:action,accept|nullable|integer|between:1,100000',
            ],
            'marketplace.token.adjust' => [
                'user_id' => 'required|integer|exists:users,id',
                'amount' => 'required|integer|between:-100000,100000|not_in:0',
                'reason' => 'required|string|max:255',
            ],
            'marketplace.contract.delegate' => ['user_id' => 'required|integer|exists:users,id', 'enabled' => 'required|boolean'],
            'marketplace.operation-reward' => [
                'action' => "$action|in:propose,approve,pay",
                'amount' => ['required_if:action,propose,approve', 'nullable', 'integer', Rule::in(MarketplaceOperationRewards::TIERS)],
            ],
            'marketplace.wipe' => ['confirm' => 'required|accepted'],
        };
    }

    public function attributes(): array
    {
        return ['uex_item_id' => 'UEX item'];
    }
}
