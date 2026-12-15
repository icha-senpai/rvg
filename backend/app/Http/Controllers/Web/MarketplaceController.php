<?php

namespace App\Http\Controllers\Web;

use App\Http\Controllers\Controller;
use App\Http\Requests\MarketplaceRequest;
use App\Models\Operation;
use App\Models\User;
use App\Services\MarketplaceCatalog;
use App\Services\MarketplaceContracts;
use App\Services\MarketplaceOperationRewards;
use App\Services\MarketplaceQuery;
use App\Services\MarketplaceShop;
use App\Services\MarketplaceTrades;
use Illuminate\Http\Request;
use Inertia\Inertia;

class MarketplaceController extends Controller
{
    public function index(Request $request, MarketplaceQuery $query, MarketplaceCatalog $catalog)
    {
        $tab = $this->tab((string) $request->query('tab', 'open'));

        return Inertia::render('Member/Marketplace', [
            ...$query->page(
                $request->user(), $tab, (string) $request->query('view', 'browse'),
                (string) $request->query('kind', ''), mb_substr(trim((string) $request->query('q', '')), 0, 160),
            ),
            'uexItems' => Inertia::optional($catalog->items(...)),
        ]);
    }

    public function history(Request $request, string $kind, int $id, MarketplaceQuery $query)
    {
        return Inertia::render('Member/MarketplaceHistory', $query->history($request->user(), $kind, $id));
    }

    public function createTrade(MarketplaceRequest $request, MarketplaceTrades $trades)
    {
        $trades->create($request->user(), $request->validated());

        return $this->market('open', 'mine', 'Listing posted.');
    }

    public function changeTrade(MarketplaceRequest $request, int $id, MarketplaceTrades $trades)
    {
        $trades->change($request->user(), $id, $request->validated('action'), $request->validated('partner_id'));

        return $this->market('open', 'mine', 'Trade updated.');
    }

    public function stock(MarketplaceRequest $request, MarketplaceShop $shop, ?int $id = null)
    {
        $shop->stock($request->user(), $request->validated(), $id);

        return $this->market('shop', 'browse', 'Stock saved.');
    }

    public function createOrder(MarketplaceRequest $request, int $id, MarketplaceShop $shop)
    {
        $shop->order($request->user(), $id, $request->validated('quantity'), $request->validated('quoted_price'));

        return $this->market('shop', 'mine', 'Order reserved. Arrange delivery with Horizon staff.');
    }

    public function resolveOrder(MarketplaceRequest $request, int $id, MarketplaceShop $shop)
    {
        $shop->resolve($request->user(), $id, $request->validated('action'));

        return $this->market('shop', 'staff', 'Order updated.');
    }

    public function adjustment(MarketplaceRequest $request, MarketplaceShop $shop)
    {
        $shop->adjust($request->user(), $request->validated('user_id'), $request->validated('amount'), $request->validated('reason'));

        return $this->market('shop', 'browse', 'Token adjustment recorded.');
    }

    public function createContract(MarketplaceRequest $request, MarketplaceContracts $contracts)
    {
        $contracts->create($request->user(), $request->validated());

        return $this->market('contracts', 'browse', 'Contract published.');
    }

    public function changeContract(MarketplaceRequest $request, int $id, MarketplaceContracts $contracts)
    {
        $contracts->change($request->user(), $id, $request->validated('action'));

        return $this->market('contracts', 'browse', 'Contract updated.');
    }

    public function submitTurnIn(MarketplaceRequest $request, int $id, MarketplaceContracts $contracts)
    {
        $contracts->submit($request->user(), $id, $request->validated('quantity'), $request->validated('notes'));

        return $this->market('contracts', 'mine', 'Turn-in sent to Horizon for review.');
    }

    public function reviewTurnIn(MarketplaceRequest $request, int $id, MarketplaceContracts $contracts)
    {
        $contracts->review($request->user(), $id, $request->validated('action'), (int) $request->validated('accepted'));

        return $this->market('contracts', 'staff', 'Turn-in updated.');
    }

    public function delegate(MarketplaceRequest $request, MarketplaceContracts $contracts)
    {
        $contracts->delegate($request->user(), User::findOrFail($request->validated('user_id')), $request->boolean('enabled'));

        return $this->market('contracts', 'browse', 'Contract handoff access updated.');
    }

    public function operationReward(MarketplaceRequest $request, Operation $operation, MarketplaceOperationRewards $rewards)
    {
        $rewards->change($request->user(), $operation, $request->validated('action'), $request->validated('amount'));

        return to_route('operations.show', $operation)->with('success', 'Activity Token reward updated.');
    }

    public function wipe(MarketplaceRequest $request, MarketplaceShop $shop)
    {
        $shop->pauseForWipe($request->user());

        return $this->market('shop', 'browse', 'Unconfirmed listings closed. Shop stock is hidden, and orders and contracts are paused.');
    }

    private function tab(string $tab): string
    {
        return in_array($tab, ['open', 'shop', 'contracts'], true) ? $tab : 'open';
    }

    private function market(string $tab, string $view, string $message)
    {
        return to_route('marketplace.index', compact('tab', 'view'))->with('success', $message);
    }
}
