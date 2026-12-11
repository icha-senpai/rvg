<?php

namespace Tests\Feature;

use App\Models\Permission;
use App\Models\Role;
use App\Models\RsiChangeRequest;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Laravel\Sanctum\Sanctum;
use Tests\TestCase;

class RsiHandleRequestIndexTest extends TestCase
{
    use RefreshDatabase;

    public function test_guest_cannot_list_rsi_change_requests(): void
    {
        $this->createChangeRequest();

        $this->getJson('/api/v1/rsi-requests')
            ->assertUnauthorized()
            ->assertJsonMissingPath('data.requests');
    }

    public function test_plain_member_cannot_list_rsi_change_requests(): void
    {
        $this->createChangeRequest();

        Sanctum::actingAs(User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]), ['access']);

        $this->getJson('/api/v1/rsi-requests')
            ->assertForbidden()
            ->assertJsonMissingPath('data.requests');
    }

    public function test_user_manager_can_list_rsi_change_requests(): void
    {
        $changeRequest = $this->createChangeRequest();

        $this->actingAsUserManager();

        $this->getJson('/api/v1/rsi-requests')
            ->assertOk()
            ->assertJsonPath('status', 'success')
            ->assertJsonPath('data.requests.0.id', $changeRequest->id);
    }

    private function createChangeRequest(): RsiChangeRequest
    {
        return RsiChangeRequest::create([
            'user_id' => User::factory()->create()->id,
            'requested_rsi_handle' => 'NewHandle',
            'notes' => 'Private note',
        ]);
    }

    private function actingAsUserManager(): User
    {
        $role = Role::create([
            'name' => 'Director',
            'slug' => 'director',
            'description' => 'Test director role',
            'is_system' => true,
        ]);

        $permission = Permission::create([
            'name' => 'Manage users',
            'slug' => 'user.manage',
            'description' => 'Manage user data, roles, and status.',
        ]);

        $role->permissions()->attach($permission->id);

        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rank' => 'admiral',
            'rank_level' => 5,
            'rsi_verified_at' => now(),
        ]);

        $user->roles()->attach($role->id);
        $user->load('roles');

        Sanctum::actingAs($user, ['access']);

        return $user;
    }
}
