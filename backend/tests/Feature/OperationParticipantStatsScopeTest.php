<?php

namespace Tests\Feature;

use App\Models\Operation;
use App\Models\OperationParticipant;
use App\Models\Role;
use App\Models\Squadron;
use App\Models\SquadronMember;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Laravel\Sanctum\Sanctum;
use Tests\TestCase;

class OperationParticipantStatsScopeTest extends TestCase
{
    use RefreshDatabase;

    public function test_manager_cannot_update_stats_of_participant_in_another_operation(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $bravoLead = $this->squadronLieutenant($bravo);

        $ownOperation = $this->operation($mallory, $alpha);
        $foreignOperation = $this->operation($bravoLead, $bravo);
        $alice = $this->participant($foreignOperation, ['kills' => 3]);

        Sanctum::actingAs($mallory, ['access']);

        $this->putJson("/api/v1/operations/{$ownOperation->id}/participants/{$alice->id}/stats", [
            'stats' => ['kills' => 999],
        ])->assertNotFound();

        $this->assertSame(['kills' => 3], $alice->fresh()->stats);
    }

    public function test_manager_cannot_update_slot_of_participant_in_another_operation(): void
    {
        $alpha = $this->squadron('Alpha');
        $bravo = $this->squadron('Bravo');
        $mallory = $this->squadronLieutenant($alpha);
        $bravoLead = $this->squadronLieutenant($bravo);

        $ownOperation = $this->operation($mallory, $alpha);
        $foreignOperation = $this->operation($bravoLead, $bravo);
        $alice = $this->participant($foreignOperation);

        Sanctum::actingAs($mallory, ['access']);

        $this->putJson("/api/v1/operations/{$ownOperation->id}/participants/{$alice->id}/slot", [
            'slot' => 'Hijacked',
        ])->assertNotFound();

        $this->assertNull($alice->fresh()->slot);
    }

    public function test_manager_can_update_stats_of_participant_in_own_operation(): void
    {
        $alpha = $this->squadron('Alpha');
        $mallory = $this->squadronLieutenant($alpha);
        $operation = $this->operation($mallory, $alpha);
        $participant = $this->participant($operation, ['kills' => 1]);

        Sanctum::actingAs($mallory, ['access']);

        $this->putJson("/api/v1/operations/{$operation->id}/participants/{$participant->id}/stats", [
            'stats' => ['kills' => 4],
        ])->assertOk();

        $this->assertSame(['kills' => 4], $participant->fresh()->stats);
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

        SquadronMember::create([
            'user_id' => $user->id,
            'squadron_id' => $squadron->id,
            'membership_status' => SquadronMember::STATUS_ACTIVE,
            'role' => SquadronMember::ROLE_LIEUTENANT,
            'joined_at' => now(),
        ]);

        return $user;
    }

    private function operation(User $creator, Squadron $squadron): Operation
    {
        $operation = new Operation();
        $operation->forceFill([
            'created_by' => $creator->id,
            'squadron_id' => $squadron->id,
            'squadron_name' => $squadron->name,
            'title' => 'Joint Patrol',
            'description' => 'Patrol.',
            'starts_at' => now()->addDay(),
            'ends_at' => now()->addDay()->addHour(),
            'visibility' => 'open',
            'operation_strictness' => 'normal',
            'status' => 'draft',
        ]);
        $operation->save();

        return $operation->fresh();
    }

    private function participant(Operation $operation, ?array $stats = null): OperationParticipant
    {
        return OperationParticipant::query()->create([
            'operation_id' => $operation->id,
            'user_id' => User::factory()->create([
                'global_status' => User::STATUS_ACTIVE,
                'rsi_verified_at' => now(),
            ])->id,
            'stats' => $stats,
        ]);
    }
}
