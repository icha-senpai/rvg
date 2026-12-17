<?php

namespace Tests\Feature;

use App\Models\LedgerTransaction;
use App\Models\Operation;
use App\Models\Role;
use App\Models\Squadron;
use App\Models\SquadronMember;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class OperationSquadronNameAuthorizationTest extends TestCase
{
    use RefreshDatabase;

    public function test_squadron_lieutenant_cannot_create_operation_tagged_with_another_squadron(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);

        $this->actingAs($mallory)
            ->post(route('operations.store', $alpha), $this->operationPayload([
                'squadron_name' => "{$alpha->name}, {$bravo->name}",
            ]))
            ->assertSessionHasErrors('squadron_name');

        $this->assertSame(0, Operation::query()->count());
    }

    public function test_squadron_lieutenant_cannot_create_global_operation_tagged_with_another_squadron(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);

        $this->actingAs($mallory)
            ->post(route('operations.storeGlobal'), $this->operationPayload([
                'squadron_name' => $bravo->name,
            ]))
            ->assertSessionHasErrors('squadron_name');

        $this->assertSame(0, Operation::query()->count());
    }

    public function test_squadron_lieutenant_can_tag_own_squadrons(): void
    {
        $alpha = $this->squadron('Alpha');
        $charlie = $this->squadron('Charlie');
        $mallory = $this->squadronLieutenant($alpha);
        $this->addMembership($mallory, $charlie, SquadronMember::ROLE_LEADER);

        $this->actingAs($mallory)
            ->post(route('operations.store', $alpha), $this->operationPayload([
                'squadron_name' => "{$alpha->name}, {$charlie->name}",
            ]))
            ->assertSessionHasNoErrors();

        $this->assertSame("{$alpha->name}, {$charlie->name}", Operation::query()->value('squadron_name'));
    }

    public function test_lieutenant_must_choose_squadron_ownership_and_visibility_on_create_and_update(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $lieutenant = $this->squadronLieutenant($alpha);
        $this->addMembership($lieutenant, $bravo, SquadronMember::ROLE_MEMBER);
        $apiHeaders = ['Authorization' => 'Bearer '.$lieutenant->createToken('operation-test')->plainTextToken];

        $this->actingAs($lieutenant)
            ->post(route('operations.storeGlobal'), $this->operationPayload())
            ->assertSessionHasErrors('squadron_id');

        $this->postJson('/api/v1/operations', $this->operationPayload(), $apiHeaders)
            ->assertUnprocessable()
            ->assertJsonValidationErrors('squadron_id');

        $this->post(route('operations.store', $bravo), $this->operationPayload())
            ->assertForbidden();

        $this->post(route('operations.store', $alpha), $this->operationPayload(['visibility' => 'open']))
            ->assertSessionHasErrors('visibility');

        $this->assertDatabaseCount('operations', 0);

        $operation = $this->operation($lieutenant, $alpha);
        $this->put(route('operations.update', $operation), ['visibility' => 'open'])
            ->assertSessionHasErrors('visibility');

        $this->assertSame('squadron', $operation->fresh()->visibility);
    }

    public function test_lieutenant_can_only_run_squadron_only_operations_they_command_as_lieutenant(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $lieutenant = $this->squadronLieutenant($alpha);
        $this->addMembership($lieutenant, $bravo, SquadronMember::ROLE_MEMBER);
        $apiHeaders = ['Authorization' => 'Bearer '.$lieutenant->createToken('operation-test')->plainTextToken];

        $owned = $this->operation($lieutenant, $alpha, ['status' => 'published']);
        $other = $this->operation($lieutenant, $bravo, ['status' => 'published']);
        $open = $this->operation($lieutenant, $alpha, ['status' => 'published', 'visibility' => 'open']);
        $global = $this->operation($lieutenant, $alpha, ['status' => 'published', 'squadron_id' => null, 'visibility' => 'open']);
        $participant = $global->participants()->create([
            'user_id' => User::factory()->create()->id,
            'attendance_status' => 'signed_up',
        ]);

        $this->actingAs($lieutenant)->get(route('operations.run', $owned))->assertOk();

        foreach ([$other, $open, $global] as $operation) {
            $this->get(route('operations.run', $operation))->assertForbidden();
            $this->post(route('operations.start', $operation))->assertForbidden();
            $this->postJson("/api/v1/operations/{$operation->id}/start", [], $apiHeaders)->assertForbidden();
        }

        $this->delete(route('operations.run.participants.destroy', [$global, $participant]))->assertForbidden();
        $this->put(route('operations.update', $global), ['visibility' => 'squadron'])->assertSessionHasErrors('squadron_id');
        $this->assertModelExists($participant);
    }

    public function test_unknown_squadron_names_are_rejected(): void
    {
        $alpha = $this->squadron('Alpha');
        $mallory = $this->squadronLieutenant($alpha);

        $this->actingAs($mallory)
            ->post(route('operations.store', $alpha), $this->operationPayload([
                'squadron_name' => "{$alpha->name}, Not A Squadron",
            ]))
            ->assertSessionHasErrors('squadron_name');
    }

    public function test_squadron_lieutenant_cannot_add_another_squadron_on_update(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $operation = $this->operation($mallory, $alpha, ['status' => 'draft']);

        $this->actingAs($mallory)
            ->put(route('operations.update', $operation), [
                'squadron_name' => "{$alpha->name}, {$bravo->name}",
            ])
            ->assertSessionHasErrors('squadron_name');

        $this->assertSame($alpha->name, $operation->fresh()->squadron_name);
    }

    public function test_update_keeps_previously_listed_squadrons(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $operation = $this->operation($mallory, $alpha, [
            'status' => 'draft',
            'squadron_name' => "{$alpha->name}, {$bravo->name}",
        ]);

        $this->actingAs($mallory)
            ->put(route('operations.update', $operation), [
                'title' => 'Renamed',
                'squadron_name' => "{$alpha->name}, {$bravo->name}",
            ])
            ->assertSessionHasNoErrors();

        $this->assertSame('Renamed', $operation->fresh()->title);
    }

    public function test_settlement_finalize_rejects_squadron_payout_to_squadron_outside_actor_authority(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $operation = $this->operation($mallory, $alpha, [
            'status' => 'completed',
            'completion_outcome' => 'success',
            'starts_at' => now()->subHour(),
            'ends_at' => now(),
            'squadron_name' => "{$alpha->name}, {$bravo->name}",
            'after_action_attendance_user_ids' => [],
            'after_action_no_show_user_ids' => [],
        ]);

        $this->actingAs($mallory)
            ->from('/portal/operations/dashboard')
            ->post(route('operations.settlement.finalize', $operation), [
                'money_rows' => [
                    [
                        'row_key' => 'bravo-pay',
                        'recipient_type' => 'squadron',
                        'recipient_squadron_id' => $bravo->id,
                        'amount' => 1000,
                    ],
                ],
                'loot_rows' => [],
            ])
            ->assertSessionHasErrors('recipient_squadron_id');

        $this->assertFalse(
            LedgerTransaction::query()->where('squadron_id', $bravo->id)->exists()
        );
    }

    public function test_settlement_finalize_allows_payout_to_operation_squadron(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $operation = $this->operation($mallory, $alpha, [
            'status' => 'completed',
            'completion_outcome' => 'success',
            'starts_at' => now()->subHour(),
            'ends_at' => now(),
            'squadron_name' => "{$alpha->name}, {$bravo->name}",
            'after_action_attendance_user_ids' => [],
            'after_action_no_show_user_ids' => [],
        ]);

        $this->actingAs($mallory)
            ->from('/portal/operations/dashboard')
            ->post(route('operations.settlement.finalize', $operation), [
                'money_rows' => [
                    [
                        'row_key' => 'alpha-pay',
                        'recipient_type' => 'squadron',
                        'recipient_squadron_id' => $alpha->id,
                        'amount' => 1000,
                    ],
                ],
                'loot_rows' => [],
            ])
            ->assertSessionHasNoErrors();
    }

    public function test_fragments_of_primary_squadron_name_do_not_exempt_other_squadrons(): void
    {
        $primary = $this->squadron('Alpha, Bravo');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($primary);

        $this->actingAs($mallory)
            ->post(route('operations.store', $primary), $this->operationPayload([
                'squadron_name' => $bravo->name,
            ]))
            ->assertSessionHasErrors('squadron_name');

        $this->assertSame(0, Operation::query()->count());
    }

    public function test_numerically_equal_squadron_names_are_each_authorized(): void
    {
        $alpha = $this->squadron('Alpha');
        $ten = $this->squadron('10');
        $this->squadron('1e1');
        $mallory = $this->squadronLieutenant($alpha);
        $this->addMembership($mallory, $ten, SquadronMember::ROLE_LEADER);

        $this->actingAs($mallory)
            ->post(route('operations.store', $alpha), $this->operationPayload([
                'squadron_name' => '10, 1e1',
            ]))
            ->assertSessionHasErrors('squadron_name');

        $this->assertSame(0, Operation::query()->count());
    }

    public function test_settlement_payload_only_offers_squadrons_the_viewer_commands(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $operation = $this->operation($mallory, $alpha, [
            'status' => 'completed',
            'completion_outcome' => 'success',
            'squadron_name' => "{$alpha->name}, {$bravo->name}",
        ]);

        $recipients = app(\App\Application\Operations\OperationSettlementViewService::class)
            ->payload($operation, $mallory, true, [], false)['eligible_recipients'];

        $squadronIds = collect($recipients)->where('recipient_type', 'squadron')->pluck('recipient_squadron_id')->all();

        $this->assertSame([$alpha->id], $squadronIds);
    }

    private function squadron(string $name): Squadron
    {
        return Squadron::query()->create([
            'name' => $name,
            'slug' => str($name)->slug('-')->value() . '-' . strtolower((string) str()->random(4)),
            'status' => 'active',
        ]);
    }

    private function squadronLieutenant(Squadron $squadron): User
    {
        $role = Role::query()->firstOrCreate(['slug' => 'lieutenant'], [
            'name' => 'Lieutenant',
            'description' => 'Test lieutenant role',
            'is_system' => true,
        ]);

        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);
        $user->roles()->attach($role->id);
        $user->load('roles');

        $this->addMembership($user, $squadron, SquadronMember::ROLE_LIEUTENANT);

        return $user;
    }

    private function addMembership(User $user, Squadron $squadron, string $role): void
    {
        SquadronMember::create([
            'user_id' => $user->id,
            'squadron_id' => $squadron->id,
            'membership_status' => SquadronMember::STATUS_ACTIVE,
            'role' => $role,
            'joined_at' => now(),
        ]);
    }

    private function operationPayload(array $overrides = []): array
    {
        return array_merge([
            'title' => 'Joint Patrol',
            'description' => 'Patrol.',
            'starts_at' => now()->addDay()->toDateTimeString(),
            'ends_at' => now()->addDay()->addHour()->toDateTimeString(),
            'operation_type' => 'operation',
            'visibility' => 'squadron',
            'operation_strictness' => 'normal',
            'status' => 'draft',
        ], $overrides);
    }

    private function operation(User $creator, Squadron $squadron, array $attributes = []): Operation
    {
        $operation = new Operation();
        $operation->forceFill(array_merge([
            'created_by' => $creator->id,
            'squadron_id' => $squadron->id,
            'squadron_name' => $squadron->name,
            'title' => 'Joint Patrol',
            'description' => 'Patrol.',
            'starts_at' => now()->addDay(),
            'ends_at' => now()->addDay()->addHour(),
            'visibility' => 'squadron',
            'operation_strictness' => 'normal',
            'status' => 'draft',
        ], $attributes));
        $operation->save();

        return $operation->fresh();
    }
}
