<?php

namespace Tests\Feature;

use App\Models\Operation;
use App\Models\OperationParticipant;
use App\Models\Role;
use App\Models\Squadron;
use App\Models\SquadronMember;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Schema;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class OperationWebInertiaFlowTest extends TestCase
{
    use RefreshDatabase;

    public function test_old_operation_links_keep_the_destination_through_login(): void
    {
        $member = User::factory()->create(['rsi_verified_at' => now()]);
        $operation = $this->makeOperation($member, ['status' => 'published']);
        $oldPath = "/operations/{$operation->id}";

        $this->get("$oldPath?tab=crew")->assertRedirect("/portal$oldPath?tab=crew");
        $this->get("/portal$oldPath?tab=crew")->assertRedirect('/login');
        $this->actingAs($member)->get('/login')->assertRedirect("/portal$oldPath?tab=crew");
        $this->get("$oldPath/calendar.ics")->assertRedirect("/portal$oldPath/calendar.ics");
    }

    public function test_dashboard_query_props_include_active_and_editing_operation_payloads(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'published',
        ]);

        $response = $this
            ->actingAs($user)
            ->get('/portal/operations/dashboard?operation=' . $operation->id . '&edit=' . $operation->id);

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Operations/OperationDashboard')
            ->where('activeOperation.operation.id', $operation->id)
            ->where('editingOperation.mission.id', $operation->id)
            ->where('editingOperation.squadronId', $operation->squadron_id)
        );
    }

    public function test_dashboard_prioritizes_running_operations_before_paginating(): void
    {
        $user = $this->actingAsDirector();

        foreach (range(1, 12) as $days) {
            $this->makeOperation($user, [
                'status' => 'published',
                'starts_at' => now()->addDays($days),
            ]);
        }

        $running = $this->makeOperation($user, [
            'status' => 'in_progress',
            'starts_at' => now()->subHour(),
        ]);

        $this->actingAs($user)
            ->get('/portal/operations/dashboard')
            ->assertInertia(fn (Assert $page) => $page
                ->has('operations.data', 12)
                ->where('operations.total', 13)
                ->where('operations.data.0.id', $running->id)
                ->where('operations.data.1.status', 'published')
            );
    }

    public function test_member_operations_query_includes_active_operation_payload(): void
    {
        /** @var User $viewer */
        $viewer = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $creator = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $operation = $this->makeOperation($creator, [
            'status' => 'published',
            'visibility' => 'open',
        ]);

        $response = $this
            ->actingAs($viewer)
            ->get('/portal/operations?operation=' . $operation->id);

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Operations/OperationsIndex')
            ->where('activeOperation.operation.id', $operation->id)
            ->where('activeOperation.operation.operation_settlement.loot_options', null)
        );
    }

    public function test_member_board_filters_current_signups_before_paginating(): void
    {
        $creator = $this->actingAsDirector();
        $member = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        foreach (range(1, 12) as $days) {
            $this->makeOperation($creator, ['status' => 'published', 'starts_at' => now()->addDays($days)]);
        }

        $joined = $this->makeOperation($creator, ['status' => 'published', 'starts_at' => now()->addWeeks(3)]);
        $joined->participants()->create(['user_id' => $member->id, 'attendance_status' => 'signed_up']);
        $signedOff = $this->makeOperation($creator, ['status' => 'published', 'starts_at' => now()->addHour()]);
        $signedOff->participants()->create([
            'user_id' => $member->id,
            'attendance_status' => 'signed_up',
            'runtime_status' => OperationParticipant::RUNTIME_STATUS_SIGNED_OFF_BEFORE_START,
        ]);
        $live = $this->makeOperation($creator, ['status' => 'in_progress', 'starts_at' => now()->subHour()]);

        $this->actingAs($member)
            ->get('/portal/operations')
            ->assertInertia(fn (Assert $page) => $page
                ->where('operations.data.0.id', $live->id)
                ->where('operations.data.1.id', $signedOff->id)
                ->where('operations.data.1.participants_count', 0)
                ->where('operations.data.1.joined_by_me', 0)
            );

        $this->actingAs($member)
            ->get('/portal/operations?view=mine')
            ->assertInertia(fn (Assert $page) => $page
                ->has('operations.data', 1)
                ->where('operations.data.0.id', $joined->id)
                ->where('operations.data.0.joined_by_me', 1)
            );
    }

    public function test_member_operations_index_hides_squadron_only_operation_from_non_members(): void
    {
        $viewer = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $creator = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $this->makeOperation($creator, [
            'status' => 'published',
            'visibility' => 'squadron',
            'squadron_name' => 'Ghost Squadron',
        ]);

        $response = $this
            ->actingAs($viewer)
            ->get('/portal/operations');

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Operations/OperationsIndex')
            ->has('operations.data', 0)
        );
    }

    public function test_member_operations_index_shows_squadron_only_operation_to_member_of_selected_squadron(): void
    {
        $viewer = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $creator = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $squadron = Squadron::create([
            'name' => 'Ghost Squadron',
            'slug' => 'ghost-squadron',
            'status' => 'active',
        ]);

        SquadronMember::create([
            'user_id' => $viewer->id,
            'squadron_id' => $squadron->id,
            'membership_status' => SquadronMember::STATUS_ACTIVE,
            'role' => SquadronMember::ROLE_MEMBER,
            'joined_at' => now(),
        ]);

        $operation = $this->makeOperation($creator, [
            'status' => 'published',
            'visibility' => 'squadron',
            'squadron_name' => 'Ghost Squadron, Nova Wing',
        ]);

        $response = $this
            ->actingAs($viewer)
            ->get('/portal/operations?operation=' . $operation->id);

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Operations/OperationsIndex')
            ->where('operations.data.0.id', $operation->id)
            ->where('activeOperation.operation.id', $operation->id)
        );
    }

    public function test_operation_start_redirects_back_to_dashboard_context(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'published',
        ]);

        $response = $this
            ->actingAs($user)
            ->from('/portal/operations/dashboard?operation=' . $operation->id)
            ->post('/portal/operations/' . $operation->id . '/start');

        $response
            ->assertRedirect('/portal/operations/dashboard?operation=' . $operation->id)
            ->assertSessionHas('success', 'Operation started.');

        $this->assertDatabaseHas('operations', [
            'id' => $operation->id,
            'status' => 'in_progress',
        ]);
    }

    public function test_operation_start_redirects_back_with_warning_when_discord_sync_needs_attention(): void
    {
        config()->set('services.bot.url', 'http://bot.test/bot');
        config()->set('services.bot.secret', 'test-secret');
        config()->set('services.discord.operation_lobby_1_channel_id', '1454413000650788949');
        config()->set('services.discord.operation_lobby_2_channel_id', '1454413003142332448');
        config()->set('services.discord.operation_category_id', '1454412961828438092');
        config()->set('services.discord.operation_member_role_id', '1454412917746438289');

        Http::fake([
            'http://bot.test/bot/operations/runtime/sync-channels' => Http::response([
                'unexpected' => 'payload',
            ], 503),
        ]);

        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'published',
        ]);

        $operation->discordChannels()->create([
            'name' => 'Hammer Team',
            'discord_channel_id' => '1999',
            'sort_order' => 0,
        ]);

        $response = $this
            ->actingAs($user)
            ->from('/portal/operations/dashboard?operation=' . $operation->id)
            ->post('/portal/operations/' . $operation->id . '/start');

        $response
            ->assertRedirect('/portal/operations/dashboard?operation=' . $operation->id)
            ->assertSessionHas('success', 'Operation started.')
            ->assertSessionHas(
                'warning',
                'Operation started, but Discord channel sync needs attention: Discord bot rejected the request (503).'
            );
    }

    public function test_operation_publish_redirects_to_show_route_by_default_with_success_message(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'draft',
        ]);

        $response = $this
            ->actingAs($user)
            ->post('/portal/operations/' . $operation->id . '/publish');

        $response
            ->assertRedirect('/portal/operations/' . $operation->id)
            ->assertSessionHas('success', 'Operation published successfully.');

        $this->assertDatabaseHas('operations', [
            'id' => $operation->id,
            'status' => 'published',
        ]);
    }

    public function test_operation_publish_stays_on_page_when_requested_and_sets_flash_operation_event(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'draft',
        ]);

        $response = $this
            ->actingAs($user)
            ->from('/portal/operations/dashboard?edit=' . $operation->id)
            ->post('/portal/operations/' . $operation->id . '/publish', [
                'stay_on_page' => true,
            ]);

        $response
            ->assertRedirect('/portal/operations/dashboard?edit=' . $operation->id)
            ->assertSessionHas('success', 'Operation published successfully.')
            ->assertSessionHas('operation', [
                'event' => 'published',
                'id' => $operation->id,
            ]);

        $this->assertDatabaseHas('operations', [
            'id' => $operation->id,
            'status' => 'published',
        ]);
    }

    public function test_operation_cancel_requires_reason_on_transition_route(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'published',
        ]);

        $response = $this
            ->actingAs($user)
            ->from('/portal/operations/dashboard?operation=' . $operation->id)
            ->post('/portal/operations/' . $operation->id . '/cancel', [
                'reason' => '',
            ]);

        $response
            ->assertRedirect('/portal/operations/dashboard?operation=' . $operation->id)
            ->assertSessionHasErrors(['reason']);

        $this->assertDatabaseHas('operations', [
            'id' => $operation->id,
            'status' => 'published',
        ]);
    }

    public function test_operation_destroy_route_cancels_with_required_reason(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'draft',
        ]);

        $response = $this
            ->actingAs($user)
            ->from('/portal/operations/dashboard?edit=' . $operation->id)
            ->delete('/portal/operations/' . $operation->id, [
                'reason' => 'Scheduling conflict with command staff.',
            ]);

        $response
            ->assertRedirect('/portal/operations/dashboard?edit=' . $operation->id)
            ->assertSessionHas('success', 'Operation canceled.');

        $this->assertDatabaseHas('operations', [
            'id' => $operation->id,
            'status' => 'canceled',
            'cancellation_reason' => 'Scheduling conflict with command staff.',
        ]);
    }

    public function test_admin_dashboard_includes_canceled_operations_and_reasons(): void
    {
        $user = $this->actingAsDirector();

        $operation = $this->makeOperation($user, [
            'status' => 'canceled',
            'cancellation_reason' => 'Weather window closed before launch.',
        ]);

        $response = $this
            ->actingAs($user)
            ->get('/portal/admin/dashboard?tab=operations');

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Admin/Dashboard')
            ->where('canceledOperations.0.id', $operation->id)
            ->where('canceledOperations.0.cancellation_reason', 'Weather window closed before launch.')
        );
    }

    public function test_cit_creator_cannot_open_dashboard_editor_for_owned_squadron_operation_without_command_role(): void
    {
        $user = $this->actingAsCit();

        $squadron = Squadron::create([
            'name' => 'Nova Squadron',
            'slug' => 'nova-squadron',
            'status' => 'active',
        ]);

        SquadronMember::create([
            'user_id' => $user->id,
            'squadron_id' => $squadron->id,
            'membership_status' => SquadronMember::STATUS_ACTIVE,
            'role' => SquadronMember::ROLE_MEMBER,
            'joined_at' => now(),
        ]);

        $operation = $this->makeOperation($user, [
            'squadron_id' => $squadron->id,
        ]);

        $response = $this
            ->actingAs($user)
            ->get('/portal/operations/dashboard?edit=' . $operation->id);

        $response->assertStatus(403);
    }

    public function test_join_and_update_slot_redirect_back_to_member_page_context(): void
    {
        /** @var User $viewer */
        $viewer = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $creator = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $operation = $this->makeOperation($creator, [
            'status' => 'published',
            'visibility' => 'open',
            'slots' => ['Pilot', 'Gunner'],
        ]);

        $joinResponse = $this
            ->actingAs($viewer)
            ->from('/portal/operations?operation=' . $operation->id)
            ->post('/portal/operations/' . $operation->id . '/join', [
                'slot' => 'Pilot',
            ]);

        $joinResponse
            ->assertRedirect('/portal/operations?operation=' . $operation->id)
            ->assertSessionHas('success', 'Joined operation.');

        /** @var OperationParticipant $participant */
        $participant = OperationParticipant::query()->firstOrFail();

        $updateResponse = $this
            ->actingAs($viewer)
            ->from('/portal/operations?operation=' . $operation->id)
            ->post('/portal/operations/' . $operation->id . '/participants/' . $participant->id . '/slot', [
                'slot' => 'Gunner',
            ]);

        $updateResponse
            ->assertRedirect('/portal/operations?operation=' . $operation->id)
            ->assertSessionHas('success', 'Role updated.');

        $this->assertDatabaseHas('operation_participants', [
            'id' => $participant->id,
            'operation_id' => $operation->id,
            'user_id' => $viewer->id,
            'slot' => 'Gunner',
        ]);
    }

    public function test_create_operation_persists_role_capacities_and_mirrored_slots(): void
    {
        $user = $this->actingAsDirector();

        $response = $this
            ->actingAs($user)
            ->post('/portal/operations', [
                'title' => 'Role Capacity Test',
                'description' => 'Testing role capacities.',
                'starts_at' => now()->addDay()->toDateTimeString(),
                'ends_at' => now()->addDay()->addHour()->toDateTimeString(),
                'operation_type' => 'operation',
                'visibility' => 'open',
                'operation_strictness' => 'normal',
                'status' => 'draft',
                'roles' => [
                    [
                        'role_display_name' => 'Pilot',
                        'capacity' => 2,
                        'sort_order' => 4,
                        'is_required' => true,
                    ],
                    [
                        'role_display_name' => 'Medic',
                        'capacity' => 1,
                        'sort_order' => 9,
                        'is_required' => false,
                    ],
                ],
            ]);

        $operation = Operation::query()->where('title', 'Role Capacity Test')->firstOrFail();

        $response->assertRedirect('/portal/operations/' . $operation->id);

        $this->assertSame(['Pilot', 'Medic'], $operation->fresh()->slots);

        $this->assertDatabaseHas('operation_roles', [
            'operation_id' => $operation->id,
            'role_display_name' => 'Pilot',
            'capacity' => 2,
            'sort_order' => 4,
            'is_required' => true,
        ]);

        $this->assertDatabaseHas('operation_roles', [
            'operation_id' => $operation->id,
            'role_display_name' => 'Medic',
            'capacity' => 1,
            'sort_order' => 9,
            'is_required' => false,
        ]);
    }

    public function test_member_active_operation_payload_hides_full_roster_but_keeps_slot_choices_and_own_role(): void
    {
        /** @var User $viewer */
        $viewer = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $creator = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $otherParticipant = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);

        $operation = $this->makeOperation($creator, [
            'status' => 'published',
            'visibility' => 'open',
            'slots' => ['Pilot', 'Gunner'],
        ]);

        OperationParticipant::create([
            'operation_id' => $operation->id,
            'user_id' => $viewer->id,
            'slot' => 'Pilot',
            'attendance_status' => 'signed_up',
        ]);

        OperationParticipant::create([
            'operation_id' => $operation->id,
            'user_id' => $otherParticipant->id,
            'slot' => 'Gunner',
            'attendance_status' => 'signed_up',
        ]);

        $operation->roles()->create([
            'role_name' => 'pilot',
            'role_display_name' => 'Pilot',
            'capacity' => 1,
        ]);

        $operation->roles()->create([
            'role_name' => 'gunner',
            'role_display_name' => 'Gunner',
            'capacity' => 2,
        ]);

        $viewerParticipant = OperationParticipant::query()
            ->where('operation_id', $operation->id)
            ->where('user_id', $viewer->id)
            ->firstOrFail();

        $otherRole = $operation->roles()->where('role_display_name', 'Gunner')->firstOrFail();
        $viewerRole = $operation->roles()->where('role_display_name', 'Pilot')->firstOrFail();

        $viewerParticipant->update([
            'operation_role_id' => $viewerRole->id,
        ]);

        OperationParticipant::query()
            ->where('operation_id', $operation->id)
            ->where('user_id', $otherParticipant->id)
            ->update([
                'operation_role_id' => $otherRole->id,
            ]);

        $response = $this
            ->actingAs($viewer)
            ->get('/portal/operations?operation=' . $operation->id);

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Operations/OperationsIndex')
            ->where('activeOperation.operation.id', $operation->id)
            ->where('activeOperation.operation.slots', ['Pilot', 'Gunner'])
            ->where('activeOperation.operation.participants_count', 2)
            ->where('activeOperation.operation.roles.0.role_display_name', 'Pilot')
            ->where('activeOperation.operation.roles.0.capacity', 1)
            ->where('activeOperation.operation.roles.0.remaining_spots', 0)
            ->where('activeOperation.operation.roles.0.is_full', true)
            ->where('activeOperation.operation.permissions.can_view_slots', false)
            ->where('activeOperation.operation.permissions.can_assign_slots', false)
            ->where('activeOperation.participants.0.user.id', $viewer->id)
            ->where('activeOperation.participants.0.user.rsi_handle', $viewer->rsi_handle)
            ->where('activeOperation.participants.0.slot', null)
            ->where('activeOperation.participants.0.role', null)
            ->where('activeOperation.participants.1.user.id', $otherParticipant->id)
            ->where('activeOperation.participants.1.slot', null)
            ->where('activeOperation.participants.1.role', null)
            ->where('activeOperation.participantsBySlot', [])
            ->where('activeOperation.unassignedParticipants', [])
            ->where('activeOperation.currentParticipant.slot', 'Pilot')
        );
    }

    private function actingAsDirector(array $attributes = []): User
    {
        $directorRole = Role::create([
            'name' => 'Director',
            'slug' => 'director',
            'description' => 'Test director role',
            'is_system' => true,
        ]);

        /** @var User $user */
        $user = User::factory()->create(array_merge([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
            'rank' => 'admiral',
            'rank_level' => 5,
        ], $attributes));

        $user->roles()->attach($directorRole->id);
        $user->load('roles');

        return $user;
    }

    private function actingAsCit(array $attributes = []): User
    {
        $citRole = Role::create([
            'name' => 'Commander in Training',
            'slug' => 'cit',
            'description' => 'Test CIT role',
            'is_system' => true,
        ]);

        /** @var User $user */
        $user = User::factory()->create(array_merge([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
            'rank' => 'cit',
            'rank_level' => 3,
        ], $attributes));

        $user->roles()->attach($citRole->id);
        $user->load('roles');

        return $user;
    }

    private function makeOperation(User $creator, array $attributes = []): Operation
    {
        $payload = array_merge([
            'created_by' => $creator->id,
            'title' => 'Stanton Patrol',
            'description' => 'Security sweep.',
            'extended_description' => 'Extended operation briefing.',
            'starts_at' => now()->addDay(),
            'ends_at' => now()->addDay()->addHour(),
            'visibility' => 'open',
            'operation_strictness' => 'normal',
            'status' => 'draft',
            'slots' => ['Pilot'],
        ], $attributes);

        $operationTypeColumn = Schema::hasColumn('operations', 'operation_type')
            ? 'operation_type'
            : 'operation_kind';

        if (! array_key_exists('operation_type', $payload) && ! array_key_exists('operation_kind', $payload)) {
            $payload[$operationTypeColumn] = 'operation';
        }

        if ($operationTypeColumn === 'operation_kind' && array_key_exists('operation_type', $payload)) {
            $payload['operation_kind'] = $payload['operation_type'];
            unset($payload['operation_type']);
        }

        if ($operationTypeColumn === 'operation_type' && array_key_exists('operation_kind', $payload)) {
            $payload['operation_type'] = $payload['operation_kind'];
            unset($payload['operation_kind']);
        }

        $operation = new Operation();
        $operation->forceFill($payload);
        $operation->save();

        return $operation->fresh();
    }
}
