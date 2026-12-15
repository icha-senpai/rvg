<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class AuthExchangeTest extends TestCase
{
    use RefreshDatabase;

    public function test_login_shows_discord_step_for_guests(): void
    {
        $response = $this->get('/login');

        $response->assertOk()->assertInertia(fn (Assert $page) => $page
            ->component('Verify')->where('verification.discordVerified', false));
    }

    public function test_login_shows_rsi_step_for_unverified_authenticated_users(): void
    {
        /** @var User $user */
        $user = User::factory()->create(['rsi_verified_at' => null]);

        $response = $this->actingAs($user)->get('/login');

        $response->assertOk()->assertInertia(fn (Assert $page) => $page
            ->component('Verify')->where('verification.discordVerified', true)
            ->where('verification.rsiVerified', false));
    }

    public function test_login_redirects_verified_authenticated_users_home(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'discord_id' => 'discord-auth-test-user',
            'rsi_verified_at' => now(),
        ]);

        $response = $this->actingAs($user)->get('/login');

        $response->assertRedirect('/portal');
        $this->get('/portal')->assertInertia(fn (Assert $page) => $page->component('Welcome'));
        $this->get('/')->assertInertia(fn (Assert $page) => $page->component('PublicTest'));
    }

    public function test_member_logout_ends_the_session_and_returns_to_the_public_homepage(): void
    {
        $member = User::factory()->create(['rsi_verified_at' => now()]);

        $this->actingAs($member)->withSession(['member_context' => true])
            ->post('/portal/logout')
            ->assertRedirect('/')
            ->assertSessionMissing('member_context');

        $this->assertGuest();
        $this->get('/portal')->assertRedirect('/login');
    }

    public function test_legacy_verification_url_still_passes_the_previous_deployment_check(): void
    {
        $this->get('/verify')->assertOk()->assertInertia(fn (Assert $page) => $page->component('Verify'));
    }
}
