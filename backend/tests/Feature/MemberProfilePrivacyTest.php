<?php

namespace Tests\Feature;

use App\Models\Role;
use App\Models\User;
use Database\Seeders\RoleAndPermissionSeeder;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class MemberProfilePrivacyTest extends TestCase
{
    use RefreshDatabase;

    private const PRIVATE_FIELDS = [
        'email',
        'discord_id',
        'notification_settings',
        'loa_note',
        'site_theme',
        'personal_tags',
    ];

    protected function setUp(): void
    {
        parent::setUp();

        $this->seed(RoleAndPermissionSeeder::class);
    }

    public function test_member_viewing_another_member_does_not_receive_private_fields(): void
    {
        $viewer = $this->verifiedUser('ViewerPilot', 'viewer-discord', ['loa_note' => null]);
        $target = $this->verifiedUser('TargetPilot', 'target-discord');

        $this->actingAs($viewer)
            ->get(route('member.profile', $target->rsi_handle))
            ->assertOk()
            ->assertInertia(function (Assert $page) use ($target) {
                $page->component('Member/userpage')
                    ->where('profileUser.id', $target->id)
                    ->where('profileUser.rsi_handle', 'TargetPilot');

                foreach (self::PRIVATE_FIELDS as $field) {
                    $page->missing("profileUser.{$field}");
                }
            })
            ->assertDontSee($target->email, false)
            ->assertDontSee('target-discord', false)
            ->assertDontSee('Away until next patch', false);
    }

    public function test_owner_viewing_their_own_profile_receives_private_fields(): void
    {
        $owner = $this->verifiedUser('OwnerPilot', 'owner-discord');

        $this->actingAs($owner)
            ->get(route('member.profile', $owner->rsi_handle))
            ->assertOk()
            ->assertInertia(fn (Assert $page) => $page
                ->where('profileUser.email', $owner->email)
                ->where('profileUser.discord_id', 'owner-discord')
                ->where('profileUser.loa_note', 'Away until next patch')
                ->where('profileUser.site_theme', 'aegis')
            );
    }

    public function test_director_viewing_another_member_receives_private_fields(): void
    {
        $director = $this->verifiedUser('DirectorPilot', 'director-discord', [
            'rank' => 'director',
            'rank_level' => 8,
        ]);
        $director->roles()->attach(Role::query()->where('slug', 'director')->firstOrFail()->id);

        $target = $this->verifiedUser('TargetPilot', 'target-discord');

        $this->actingAs($director->fresh())
            ->get(route('member.profile', $target->rsi_handle))
            ->assertOk()
            ->assertInertia(fn (Assert $page) => $page
                ->where('profileUser.email', $target->email)
                ->where('profileUser.discord_id', 'target-discord')
                ->where('profileUser.loa_note', 'Away until next patch')
            );
    }

    private function verifiedUser(string $handle, string $discordId, array $attributes = []): User
    {
        return User::factory()->create(array_merge([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
            'rsi_handle' => $handle,
            'discord_id' => $discordId,
            'loa_note' => 'Away until next patch',
            'site_theme' => 'aegis',
        ], $attributes));
    }
}
