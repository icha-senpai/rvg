<?php

namespace Tests\Feature;

use App\Models\Squadron;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Route;
use Laravel\Sanctum\Sanctum;
use Tests\TestCase;

class ApiAuthenticationGateTest extends TestCase
{
    use RefreshDatabase;

    public function test_every_protected_api_v1_route_requires_sanctum_auth_and_rsi_verification(): void
    {
        $public = ['api/v1/ping'];
        $botSecret = ['api/v1/discord/identity/{discordId}'];

        $routes = collect(Route::getRoutes()->getRoutes())
            ->filter(fn ($route) => str_starts_with($route->uri(), 'api/v1/'))
            ->reject(fn ($route) => str_starts_with($route->uri(), 'api/v1/bot/'))
            ->reject(fn ($route) => in_array($route->uri(), $public, true))
            ->reject(fn ($route) => in_array($route->uri(), $botSecret, true));

        $this->assertNotEmpty($routes);

        foreach ($routes as $route) {
            $middleware = $route->gatherMiddleware();

            $this->assertContains('auth:sanctum', $middleware, $route->uri());
            $this->assertContains('rsi.verified', $middleware, $route->uri());
        }
    }

    public function test_bot_facing_api_v1_routes_require_bot_secret(): void
    {
        $routes = collect(Route::getRoutes()->getRoutes())
            ->filter(fn ($route) => $route->uri() === 'api/v1/discord/identity/{discordId}');

        $this->assertCount(1, $routes);

        foreach ($routes as $route) {
            $this->assertContains('verify.bot.secret', $route->gatherMiddleware(), $route->uri());
        }
    }

    public function test_guest_receives_401_from_protected_api_routes(): void
    {
        $this->getJson('/api/v1/squadrons')->assertUnauthorized();
        $this->getJson('/api/v1/me')->assertUnauthorized();
    }

    public function test_guest_with_session_style_referer_still_receives_401(): void
    {
        $this->withHeaders([
            'Referer' => config('app.url'),
            'Origin' => config('app.url'),
        ])->getJson('/api/v1/squadrons')->assertUnauthorized();
    }

    public function test_rsi_unverified_user_receives_403_from_member_api_routes(): void
    {
        $squadron = Squadron::create([
            'name' => 'Void Rangers',
            'slug' => 'void-rangers',
            'status' => 'active',
            'recruiting' => true,
        ]);

        Sanctum::actingAs(User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => null,
        ]), ['access']);

        $this->getJson('/api/v1/squadrons')
            ->assertForbidden()
            ->assertJsonPath('status', 'rsi_unverified')
            ->assertJsonMissingPath('data');

        $this->getJson("/api/v1/squadrons/{$squadron->id}/members")
            ->assertForbidden()
            ->assertJsonPath('status', 'rsi_unverified');

        $this->postJson("/api/v1/squadrons/{$squadron->id}/join")
            ->assertForbidden()
            ->assertJsonPath('status', 'rsi_unverified');

        $this->postJson('/api/v1/rsi-requests', ['requested_rsi_handle' => 'Mallory'])
            ->assertForbidden()
            ->assertJsonPath('status', 'rsi_unverified');

        $this->assertDatabaseCount('rsi_change_requests', 0);
    }

    public function test_rsi_verified_user_can_reach_member_api_routes(): void
    {
        Sanctum::actingAs(User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]), ['access']);

        $this->getJson('/api/v1/squadrons')->assertOk();
    }
}
