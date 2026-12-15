<?php

namespace App\Services;

use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;

class MarketplaceCatalog
{
    public function items(): array
    {
        return $this->namedItems()
            ->leftJoin('uex_categories as category', 'category.uex_id', '=', 'item.category_uex_id')
            ->leftJoin('uex_companies as maker', 'maker.uex_id', '=', 'item.company_uex_id')
            ->orderByRaw('lower(item.name)')->orderBy('item.uex_id')
            ->get(['item.uex_id', 'item.name', 'item.type', 'category.name as category', 'maker.name as maker'])
            ->all();
    }

    public function itemName(int $id): string
    {
        $name = $this->namedItems()->where('item.uex_id', $id)->value('item.name');
        if ($name === null) {
            throw ValidationException::withMessages(['uex_item_id' => 'Choose an item from the UEX catalog. If it was removed, reopen the form and select another item.']);
        }

        return trim($name);
    }

    private function namedItems(): Builder
    {
        return DB::table('uex_items as item')->whereRaw('length(trim(item.name)) between 1 and 160');
    }
}
