<?php

namespace Tests\Feature;

use App\Models\Operation;
use App\Models\Role;
use App\Models\Squadron;
use App\Models\User;
use Database\Seeders\RoleAndPermissionSeeder;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class MarketplaceTest extends TestCase
{
    use RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();
        $this->seed(RoleAndPermissionSeeder::class);
    }

    public function test_trade_requires_both_players_and_expired_reservations_do_not_reveal_partners(): void
    {
        $this->catalogItem(101, 'Tractor Beam');
        $seller = $this->member();
        $buyer = $this->member();
        $replacement = $this->member();
        $this->actingAs($seller)->post('/portal/marketplace/trades', [
            'kind' => 'wanted', 'uex_item_id' => 101, 'quantity' => 2, 'unit_price' => 1200,
        ])->assertSessionHasNoErrors();
        $id = DB::table('market_trades')->sole()->id;
        $path = "/portal/marketplace/trades/$id";
        $this->post($path, ['action' => 'reserve'])->assertSessionHasErrors('marketplace');
        $this->actingAs($buyer)->post($path, ['action' => 'reserve'])->assertSessionHasNoErrors();
        $this->travel(25)->hours();
        $this->actingAs($replacement)->get('/portal/marketplace?kind=wanted&q=Tractor')
            ->assertInertia(fn (Assert $page) => $page->has('rows.data', 1)
                ->where('rows.data.0.status', 'open')->missing('rows.data.0.partner_id'));
        $this->get("/portal/marketplace/history/trade/$id")->assertNotFound();
        $this->post($path, ['action' => 'reserve'])->assertSessionHasNoErrors();
        $this->actingAs($seller)->post($path, ['action' => 'confirm', 'partner_id' => $buyer->id])->assertSessionHasErrors('marketplace');
        $this->post($path, ['action' => 'confirm', 'partner_id' => $replacement->id])->assertSessionHasNoErrors();
        $this->travel(25)->hours();
        $this->assertDatabaseHas('market_trades', ['id' => $id, 'status' => 'reserved']);
        $this->actingAs($buyer)->post($path, ['action' => 'confirm', 'partner_id' => $replacement->id])->assertSessionHasErrors('marketplace');
        $this->actingAs($replacement)->post($path, ['action' => 'dispute', 'partner_id' => $replacement->id])->assertSessionHasErrors('action');
        $this->assertDatabaseHas('market_trades', ['id' => $id, 'status' => 'reserved']);
        $this->post($path, ['action' => 'confirm', 'partner_id' => $replacement->id])->assertSessionHasNoErrors();
        $this->assertDatabaseHas('market_trades', ['id' => $id, 'status' => 'completed']);
        $this->assertDatabaseCount('market_token_entries', 0);
    }

    public function test_shop_reserves_stock_and_tokens_together_and_only_directors_can_resolve(): void
    {
        $this->catalogItem(102, 'Mining Laser');
        $director = $this->member('tech_director');
        $commander = $this->member('commander');
        $buyer = $this->member();
        $stock = ['uex_item_id' => 102, 'available' => 2, 'price' => 10, 'listed' => true];
        $this->actingAs($commander)->post('/portal/marketplace/stock', $stock)->assertForbidden();
        $this->actingAs($director)->post('/portal/marketplace/stock', $stock)->assertSessionHasNoErrors();
        $this->post('/portal/marketplace/tokens/adjust', ['user_id' => $buyer->id, 'amount' => 15, 'reason' => 'Test credit'])
            ->assertSessionHasNoErrors();
        $id = DB::table('market_stock')->sole()->id;
        $this->actingAs($buyer)->post("/portal/marketplace/stock/$id/order", ['quantity' => 1, 'quoted_price' => 9])->assertSessionHasErrors('marketplace');
        $this->post("/portal/marketplace/stock/$id/order", ['quantity' => 2, 'quoted_price' => 10])->assertSessionHasErrors('marketplace');
        $this->assertDatabaseCount('market_orders', 0);
        $this->post("/portal/marketplace/stock/$id/order", ['quantity' => 1, 'quoted_price' => 10])->assertSessionHasNoErrors();
        $order = DB::table('market_orders')->sole()->id;
        $this->get('/portal/marketplace?tab=shop&view=mine')->assertInertia(fn (Assert $page) => $page
            ->where('balance', 5)->where('rows.data.0.status', 'reserved'));
        $this->actingAs($commander)->post("/portal/marketplace/orders/$order", ['action' => 'fulfill'])->assertForbidden();
        $this->get("/portal/marketplace/history/order/$order")->assertNotFound();
        $this->actingAs($director)->post('/portal/marketplace/game-wipe', ['confirm' => true])->assertSessionHasNoErrors();
        $this->assertDatabaseHas('market_orders', ['id' => $order, 'status' => 'paused']);
        $this->assertDatabaseHas('market_stock', ['id' => $id, 'listed' => false]);
        $this->assertSame(5, $this->balance($buyer));
        $this->post("/portal/marketplace/orders/$order", ['action' => 'fulfill'])->assertSessionHasErrors('marketplace');
        $this->post("/portal/marketplace/orders/$order", ['action' => 'cancel'])->assertSessionHasNoErrors();
        $this->post("/portal/marketplace/orders/$order", ['action' => 'cancel'])->assertSessionHasErrors('marketplace');
        $this->assertDatabaseHas('market_stock', ['id' => $id, 'available' => 2]);
        $this->assertSame(15, $this->balance($buyer));
        $this->post("/portal/marketplace/stock/$id", $stock)->assertSessionHasNoErrors();
        $this->actingAs($buyer)->post("/portal/marketplace/stock/$id/order", ['quantity' => 1, 'quoted_price' => 10])->assertSessionHasNoErrors();
        $order = DB::table('market_orders')->max('id');
        $this->actingAs($director)->post("/portal/marketplace/orders/$order", ['action' => 'fulfill'])->assertSessionHasNoErrors();
        $this->assertDatabaseHas('market_stock', ['id' => $id, 'available' => 1]);
        $this->assertSame(5, $this->balance($buyer));
    }

    public function test_partial_contract_pays_only_accepted_units_and_delegation_does_not_grant_shop_access(): void
    {
        $director = $this->member('director');
        $commander = $this->member('commander');
        $first = $this->member();
        $second = $this->member();
        $this->actingAs($director)->post('/portal/marketplace/contracts', [
            'title' => 'Fuel Drive', 'requirement' => 'Fuel', 'instructions' => 'Deliver units.', 'target' => 6, 'mode' => 'partial', 'token_rate' => 3,
        ])->assertSessionHasNoErrors();
        $contract = DB::table('market_contracts')->sole()->id;
        foreach ([$first, $second] as $member) {
            $this->actingAs($member)->post("/portal/marketplace/contracts/$contract/turn-in", ['quantity' => 4])->assertSessionHasNoErrors();
        }
        $turns = DB::table('market_turn_ins')->orderBy('id')->pluck('id');
        $this->actingAs($commander)->post("/portal/marketplace/turn-ins/{$turns[0]}", ['action' => 'accept', 'accepted' => 4])->assertForbidden();
        $this->actingAs($director)->post('/portal/marketplace/contracts/delegate', ['user_id' => $first->id, 'enabled' => true])->assertSessionHasErrors('marketplace');
        $this->post('/portal/marketplace/contracts/delegate', ['user_id' => $commander->id, 'enabled' => true])->assertSessionHasNoErrors();
        $this->actingAs($commander)->get('/portal/marketplace?tab=contracts&view=staff')
            ->assertInertia(fn (Assert $page) => $page->has('rows.data', 2)->where('canManage', false)->where('canFulfill', true));
        $this->post('/portal/marketplace/tokens/adjust', ['user_id' => $commander->id, 'amount' => 100, 'reason' => 'Unauthorized'])->assertForbidden();
        $this->post("/portal/marketplace/turn-ins/{$turns[0]}", ['action' => 'accept', 'accepted' => 4])->assertSessionHasNoErrors();
        $this->post("/portal/marketplace/turn-ins/{$turns[0]}", ['action' => 'accept', 'accepted' => 1])->assertSessionHasErrors('marketplace');
        $this->post("/portal/marketplace/turn-ins/{$turns[1]}", ['action' => 'accept', 'accepted' => 4])->assertSessionHasErrors('marketplace');
        $this->post("/portal/marketplace/turn-ins/{$turns[1]}", ['action' => 'accept', 'accepted' => 2])->assertSessionHasNoErrors();
        $this->assertSame(12, $this->balance($first));
        $this->assertSame(6, $this->balance($second));
        $this->assertDatabaseHas('market_contracts', ['id' => $contract, 'accepted' => 6, 'status' => 'completed']);
    }

    public function test_squadron_contracts_gate_visibility_and_send_shared_stock_rewards(): void
    {
        $this->catalogItem(103, 'Salvage Kit');
        $staff = $this->member('director');
        $leader = $this->member('commander');
        $member = $this->member();
        $outsider = $this->member();
        $squadron = Squadron::create(['name' => 'Echo', 'slug' => 'echo', 'status' => 'active', 'leader_id' => $leader->id]);
        $squadron->members()->create(['user_id' => $leader->id, 'role' => 'leader', 'membership_status' => 'active']);
        $squadron->members()->create(['user_id' => $member->id, 'role' => 'member', 'membership_status' => 'active']);
        $this->actingAs($staff)->post('/portal/marketplace/stock', ['uex_item_id' => 103, 'available' => 2, 'price' => 5, 'listed' => true])->assertSessionHasNoErrors();
        $stock = DB::table('market_stock')->sole()->id;
        $this->post('/portal/marketplace/contracts', [
            'title' => 'Squadron salvage', 'requirement' => 'Scrap', 'instructions' => 'Deliver a full load.', 'target' => 5, 'mode' => 'whole',
            'token_rate' => 0, 'squadron_id' => $squadron->id, 'reward_stock_id' => $stock, 'item_rate' => 1,
        ])->assertSessionHasNoErrors();
        $contract = DB::table('market_contracts')->sole()->id;
        $this->assertDatabaseHas('market_stock', ['id' => $stock, 'available' => 1]);
        $this->actingAs($outsider)->get('/portal/marketplace?tab=contracts')->assertInertia(fn (Assert $page) => $page->has('rows.data', 0));
        $this->post("/portal/marketplace/contracts/$contract", ['action' => 'claim'])->assertForbidden();
        $this->actingAs($member)->get('/portal/marketplace?tab=contracts')->assertInertia(fn (Assert $page) => $page->has('rows.data', 1));
        $this->post("/portal/marketplace/contracts/$contract", ['action' => 'claim'])->assertForbidden();
        $this->actingAs($leader)->post("/portal/marketplace/contracts/$contract", ['action' => 'claim'])->assertSessionHasNoErrors();
        $this->post("/portal/marketplace/contracts/$contract/turn-in", ['quantity' => 4])->assertSessionHasErrors('marketplace');
        $this->post("/portal/marketplace/contracts/$contract/turn-in", ['quantity' => 5])->assertSessionHasNoErrors();
        $turn = DB::table('market_turn_ins')->sole()->id;
        $this->actingAs($staff)->post("/portal/marketplace/turn-ins/$turn", ['action' => 'accept', 'accepted' => 4])->assertSessionHasErrors('marketplace');
        $this->post("/portal/marketplace/turn-ins/$turn", ['action' => 'accept', 'accepted' => 5])->assertSessionHasNoErrors();
        $this->post("/portal/marketplace/turn-ins/$turn", ['action' => 'deliver'])->assertSessionHasNoErrors();
        $this->assertNotNull(DB::table('market_turn_ins')->sole()->reward_delivered_at);
        $this->assertSame(0, $this->balance($leader));
        $squadron->delete();
        $this->assertDatabaseHas('market_contracts', ['id' => $contract, 'squadron_id' => null, 'squadron_name' => 'Echo']);
        $this->actingAs($outsider)->get("/portal/marketplace/history/turn-in/$turn")->assertNotFound();
    }

    public function test_operation_reward_is_approved_before_start_and_paid_once_for_aar_attendance(): void
    {
        $staff = $this->member('director');
        $attendee = $this->member();
        $noShow = $this->member();
        $operation = Operation::create([
            'title' => 'Convoy', 'created_by' => $staff->id, 'status' => 'published', 'visibility' => 'open',
            'starts_at' => now()->addDay(), 'operation_type' => 'operation',
        ]);
        $path = "/portal/marketplace/operations/{$operation->id}/reward";
        $this->actingAs($staff)->post($path, ['action' => 'propose', 'amount' => 10])->assertSessionHasNoErrors();
        $this->actingAs($attendee)->get("/portal/operations/{$operation->id}")->assertInertia(fn (Assert $page) => $page
            ->where('operation.activity_token_reward', null));
        $this->post($path, ['action' => 'approve', 'amount' => 10])->assertForbidden();
        $this->actingAs($staff)->post($path, ['action' => 'approve', 'amount' => 5])->assertSessionHasErrors('reward');
        $this->post($path, ['action' => 'approve', 'amount' => 10])->assertSessionHasNoErrors();
        $this->actingAs($attendee)->get("/portal/operations/{$operation->id}")->assertInertia(fn (Assert $page) => $page
            ->where('operation.activity_token_reward', 10));
        $operation->update(['status' => 'completed']);
        $this->actingAs($staff)->post($path, ['action' => 'pay'])->assertSessionHasErrors('reward');
        $operation->update(['after_action_report' => 'Attendance reviewed.', 'after_action_attendance_user_ids' => [$attendee->id],
            'after_action_no_show_user_ids' => [$noShow->id]]);
        $this->post($path, ['action' => 'pay'])->assertSessionHasNoErrors();
        $this->post($path, ['action' => 'pay'])->assertSessionHasErrors('reward');
        $this->assertSame(10, $this->balance($attendee));
        $this->assertSame(0, $this->balance($noShow));
        $this->post('/portal/marketplace/game-wipe', ['confirm' => true])->assertSessionHasNoErrors();
        $this->assertSame(10, $this->balance($attendee));
    }

    public function test_new_listings_use_the_catalog_and_existing_stock_keeps_its_saved_name(): void
    {
        $this->catalogItem(104, 'Ripper SMG');
        $staff = $this->member('director');
        $trade = ['kind' => 'sale', 'quantity' => 1, 'unit_price' => 100, 'item' => 'Client-supplied name'];
        $stock = ['available' => 3, 'price' => 5, 'listed' => true, 'item' => 'Client-supplied name'];

        $this->actingAs($staff)->get('/portal/marketplace')->assertInertia(fn (Assert $page) => $page
            ->missing('uexItems')->reloadOnly('uexItems', fn (Assert $page) => $page
                ->has('uexItems', 1)->where('uexItems.0.name', 'Ripper SMG')));
        $this->post('/portal/marketplace/trades', $trade)->assertSessionHasErrors('uex_item_id');
        $this->post('/portal/marketplace/trades', [...$trade, 'uex_item_id' => 999])->assertSessionHasErrors('uex_item_id');
        $this->post('/portal/marketplace/trades', [...$trade, 'uex_item_id' => 104])->assertSessionHasNoErrors();
        $this->assertDatabaseHas('market_trades', ['item' => 'Ripper SMG', 'uex_item_id' => 104]);
        $this->post('/portal/marketplace/stock', $stock)->assertSessionHasErrors('uex_item_id');
        $this->post('/portal/marketplace/stock', [...$stock, 'uex_item_id' => 104])->assertSessionHasNoErrors();
        $id = DB::table('market_stock')->sole()->id;
        DB::table('uex_items')->where('uex_id', 104)->update(['name' => 'Renamed in UEX']);
        $this->post("/portal/marketplace/stock/$id", [...$stock, 'uex_item_id' => 104, 'available' => 2])->assertSessionHasNoErrors();
        $this->assertDatabaseHas('market_stock', ['id' => $id, 'item' => 'Ripper SMG', 'uex_item_id' => 104, 'available' => 2]);

        $legacy = DB::table('market_stock')->insertGetId(['item' => 'Legacy Item', 'available' => 1, 'price' => 5]);
        $this->post("/portal/marketplace/stock/$legacy", $stock)->assertSessionHasNoErrors();
        $this->assertDatabaseHas('market_stock', ['id' => $legacy, 'item' => 'Legacy Item', 'uex_item_id' => null, 'available' => 3]);
    }

    private function catalogItem(int $id, string $name): void
    {
        DB::table('uex_items')->insert(['uex_id' => $id, 'name' => $name, 'source_payload' => '{}', 'last_synced_at' => now()]);
    }

    private function member(string $role = 'member'): User
    {
        $user = User::factory()->create(['global_status' => User::STATUS_ACTIVE, 'rsi_verified_at' => now()]);
        $user->roles()->attach(Role::where('slug', $role)->sole());

        return $user;
    }

    private function balance(User $user): int
    {
        return (int) DB::table('market_token_entries')->where('user_id', $user->id)->sum('amount');
    }
}
