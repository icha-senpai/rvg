<?php

namespace Tests\Feature;

use App\Helpers\WebAuthRedirect;
use App\Models\User;
use App\Services\DiscordGuildMembershipService;
use App\Services\DiscordOAuthService;
use App\Services\DiscordUserSyncService;
use GuzzleHttp\Client as GuzzleClient;
use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Psr7\Response as GuzzleResponse;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Http;
use Inertia\Testing\AssertableInertia as Assert;
use Laravel\Socialite\Facades\Socialite;
use Mockery\MockInterface;
use SocialiteProviders\Discord\Provider as DiscordProvider;
use Tests\TestCase;

class AuthFlowTest extends TestCase
{
    use RefreshDatabase;

    public function test_verify_page_renders_for_guests(): void
    {
        $response = $this->get('/login');

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Verify')
            ->where('verification.discordVerified', false)
            ->where('verification.rsiVerified', false)
            ->where('verification.code', null)
        );
    }

    public function test_verify_page_redirects_home_for_verified_users(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-verified-user',
            'rsi_verified_at' => now(),
        ]);

        $response = $this->actingAs($user)->get('/login');

        $response->assertRedirect('/portal');
    }

    public function test_verify_page_redirects_verified_users_to_their_intended_url(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-verified-user-intended',
            'rsi_verified_at' => now(),
        ]);

        $response = $this
            ->withSession([
                WebAuthRedirect::INTENDED_URL_SESSION_KEY => url('/portal/members'),
            ])
            ->actingAs($user)
            ->get('/login');

        $response
            ->assertRedirect('/portal/members')
            ->assertSessionMissing(WebAuthRedirect::INTENDED_URL_SESSION_KEY);
    }

    public function test_generate_code_requires_authentication(): void
    {
        $response = $this->post('/login/code');

        $response->assertRedirect('/login');
    }

    public function test_generate_code_returns_and_persists_a_code_for_an_authenticated_user(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
        ]);

        $response = $this->actingAs($user)->post('/login/code');

        $response
            ->assertRedirect(route('login'))
            ->assertSessionHas('success', 'Your verification code has been generated successfully. It will expire in 10 minutes.');

        $user->refresh();

        $this->assertNotNull($user->verification_code);
        $this->assertMatchesRegularExpression('/^[A-Z0-9]{3}-\d{3}$/', $user->verification_code);
        $this->assertNotNull($user->verification_expires_at);
    }

    public function test_verify_page_shows_existing_code_for_an_authenticated_unverified_user(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_PENDING,
            'discord_id' => 'discord-user-1',
            'verification_code' => 'ABC-123',
            'verification_expires_at' => now()->addMinutes(10),
        ]);

        $response = $this->actingAs($user)->get('/login');

        $response->assertInertia(fn (Assert $page) => $page
            ->component('Verify')
            ->where('verification.discordVerified', true)
            ->where('verification.rsiVerified', false)
            ->where('verification.code', 'ABC-123')
        );
    }

    public function test_verify_rsi_requires_authentication(): void
    {
        $response = $this->post('/login/rsi', [
            'rsi_handle' => 'PilotHandle',
        ]);

        $response->assertRedirect('/login');
    }

    public function test_verify_rsi_marks_the_authenticated_user_as_verified(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_PENDING,
            'discord_id' => 'discord-user-2',
            'verification_code' => 'ABC-123',
            'verification_expires_at' => now()->addMinutes(10),
        ]);

        Http::fake([
            'https://robertsspaceindustries.com/*' => Http::response($this->rsiProfileHtml('SRN', 'ABC-123'), 200),
        ]);

        $response = $this->actingAs($user)->post('/login/rsi', [
            'rsi_handle' => 'PilotHandle',
        ]);

        $response
            ->assertRedirect('/portal')
            ->assertSessionHas('success', 'Account verified successfully!');

        $user->refresh();

        $this->assertSame('PilotHandle', $user->rsi_handle);
        $this->assertNotNull($user->rsi_verified_at);
        $this->assertNull($user->verification_code);
        $this->assertNull($user->verification_expires_at);
    }

    public function test_verify_rsi_redirects_to_their_intended_url_after_success(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_PENDING,
            'discord_id' => 'discord-user-intended-rsi',
            'verification_code' => 'ABC-123',
            'verification_expires_at' => now()->addMinutes(10),
        ]);

        Http::fake([
            'https://robertsspaceindustries.com/*' => Http::response($this->rsiProfileHtml('SRN', 'ABC-123'), 200),
        ]);

        $response = $this
            ->withSession([
                WebAuthRedirect::INTENDED_URL_SESSION_KEY => url('/portal/members'),
            ])
            ->actingAs($user)
            ->post('/login/rsi', [
                'rsi_handle' => 'PilotHandle',
            ]);

        $response
            ->assertRedirect('/portal/members')
            ->assertSessionHas('success', 'Account verified successfully!')
            ->assertSessionMissing(WebAuthRedirect::INTENDED_URL_SESSION_KEY);
    }

    public function test_verify_rsi_ignores_org_references_in_the_profile_bio(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_PENDING,
            'discord_id' => 'discord-user-bio-org',
            'verification_code' => 'ABC-123',
            'verification_expires_at' => now()->addMinutes(10),
        ]);

        $bio = 'ABC-123 /en/orgs/SRN <a href="/orgs/SRN">SRN</a> <a href="/en/orgs/SRN">SRN</a>';

        Http::fake([
            'https://robertsspaceindustries.com/*' => Http::response($this->rsiProfileHtml(null, $bio), 200),
        ]);

        $response = $this->actingAs($user)->post('/login/rsi', [
            'rsi_handle' => 'PilotHandle',
        ]);

        $response->assertSessionHasErrors('verification');

        $user->refresh();

        $this->assertNull($user->rsi_verified_at);
        $this->assertNull($user->rsi_handle);
        $this->assertSame(User::STATUS_PENDING, $user->global_status);
    }

    public function test_verify_rsi_uses_the_main_org_section_over_bio_references(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_PENDING,
            'discord_id' => 'discord-user-other-org',
            'verification_code' => 'ABC-123',
            'verification_expires_at' => now()->addMinutes(10),
        ]);

        Http::fake([
            'https://robertsspaceindustries.com/*' => Http::response(
                $this->rsiProfileHtml('OTHER', 'ABC-123 <a href="/orgs/SRN">SRN</a> /en/orgs/SRN'),
                200
            ),
        ]);

        $response = $this->actingAs($user)->post('/login/rsi', [
            'rsi_handle' => 'PilotHandle',
        ]);

        $response->assertSessionHasErrors('verification');

        $this->assertNull($user->refresh()->rsi_verified_at);
    }

    public function test_discord_redirect_uses_the_oauth_service_redirect(): void
    {
        $this->mock(DiscordOAuthService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('redirect')
                ->once()
                ->andReturn(redirect('https://discord.test/oauth'));
        });

        $response = $this->get('/auth/discord');

        $response->assertRedirect('https://discord.test/oauth');
    }

    public function test_discord_callback_redirects_to_verify_when_auth_succeeds(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-user-6',
        ]);

        $discordUser = $this->fakeDiscordUser('discord-user-6', 'Discord User', 'Discord Nick');

        $this->mock(DiscordOAuthService::class, function (MockInterface $mock) use ($discordUser): void {
            $mock->shouldReceive('getUser')
                ->once()
                ->withNoArgs()
                ->andReturn($discordUser);
        });

        $this->mock(DiscordGuildMembershipService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('checkMembership')
                ->once()
                ->with('discord-user-6')
                ->andReturn(true);
        });

        $this->mock(DiscordUserSyncService::class, function (MockInterface $mock) use ($discordUser, $user): void {
            $mock->shouldReceive('syncBasicUser')
                ->once()
                ->with($discordUser)
                ->andReturn($user);
        });

        $response = $this->get('/auth/discord/callback');

        $response
            ->assertRedirect(route('login'))
            ->assertSessionHas('hz_auth_started_at');

        $this->assertAuthenticatedAs($user);
    }

    public function test_discord_callback_redirects_verified_users_to_their_intended_url(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-user-verified-intended',
            'rsi_verified_at' => now(),
        ]);

        $discordUser = $this->fakeDiscordUser('discord-user-verified-intended', 'Discord User', 'Discord Nick');

        $this->mock(DiscordOAuthService::class, function (MockInterface $mock) use ($discordUser): void {
            $mock->shouldReceive('getUser')
                ->once()
                ->withNoArgs()
                ->andReturn($discordUser);
        });

        $this->mock(DiscordGuildMembershipService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('checkMembership')
                ->once()
                ->with('discord-user-verified-intended')
                ->andReturn(true);
        });

        $this->mock(DiscordUserSyncService::class, function (MockInterface $mock) use ($discordUser, $user): void {
            $mock->shouldReceive('syncBasicUser')
                ->once()
                ->with($discordUser)
                ->andReturn($user);
        });

        $response = $this
            ->withSession([
                WebAuthRedirect::INTENDED_URL_SESSION_KEY => url('/portal/members'),
            ])
            ->get('/auth/discord/callback');

        $response
            ->assertRedirect('/portal/members')
            ->assertSessionHas('hz_auth_started_at')
            ->assertSessionMissing(WebAuthRedirect::INTENDED_URL_SESSION_KEY);

        $this->assertAuthenticatedAs($user);
    }

    public function test_discord_callback_falls_back_home_when_intended_url_is_invalid(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-user-invalid-intended',
            'rsi_verified_at' => now(),
        ]);

        $discordUser = $this->fakeDiscordUser('discord-user-invalid-intended', 'Discord User', 'Discord Nick');

        $this->mock(DiscordOAuthService::class, function (MockInterface $mock) use ($discordUser): void {
            $mock->shouldReceive('getUser')
                ->once()
                ->withNoArgs()
                ->andReturn($discordUser);
        });

        $this->mock(DiscordGuildMembershipService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('checkMembership')
                ->once()
                ->with('discord-user-invalid-intended')
                ->andReturn(true);
        });

        $this->mock(DiscordUserSyncService::class, function (MockInterface $mock) use ($discordUser, $user): void {
            $mock->shouldReceive('syncBasicUser')
                ->once()
                ->with($discordUser)
                ->andReturn($user);
        });

        $response = $this
            ->withSession([
                WebAuthRedirect::INTENDED_URL_SESSION_KEY => 'https://evil.example/steal-session',
            ])
            ->get('/auth/discord/callback');

        $response
            ->assertRedirect('/portal')
            ->assertSessionMissing(WebAuthRedirect::INTENDED_URL_SESSION_KEY);
    }

    public function test_protected_web_page_redirects_guests_to_verify_and_stores_intended_url(): void
    {
        $response = $this->get('/portal/members');

        $response
            ->assertRedirect('/login')
            ->assertSessionHas(WebAuthRedirect::INTENDED_URL_SESSION_KEY, url('/portal/members'));
    }

    public function test_protected_inertia_page_visit_forces_a_verify_location_redirect(): void
    {
        $response = $this
            ->withHeaders([
                'X-Inertia' => 'true',
                'X-Requested-With' => 'XMLHttpRequest',
            ])
            ->get('/portal/members');

        $response
            ->assertStatus(409)
            ->assertHeader('X-Inertia-Location', route('login'))
            ->assertSessionHas(WebAuthRedirect::INTENDED_URL_SESSION_KEY, url('/portal/members'));
    }

    public function test_expired_web_session_redirects_to_verify_and_stores_intended_url(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-user-expired-session',
            'rsi_verified_at' => now(),
        ]);

        $response = $this
            ->withSession([
                'hz_auth_started_at' => now()->subDays(8)->toIso8601String(),
            ])
            ->actingAs($user)
            ->get('/portal/members');

        $response
            ->assertRedirect('/login')
            ->assertSessionHas(WebAuthRedirect::INTENDED_URL_SESSION_KEY, url('/portal/members'));

        $this->assertGuest();
    }

    public function test_protected_api_endpoint_returns_json_401_for_guests(): void
    {
        $response = $this->getJson('/api/v1/me');

        $response
            ->assertStatus(401)
            ->assertJson([
                'message' => 'Unauthenticated.',
            ]);
    }

    public function test_discord_callback_redirects_to_not_in_guild_when_membership_fails(): void
    {
        $discordUser = $this->fakeDiscordUser('discord-user-7', 'Discord User', 'Discord Nick');

        $this->mock(DiscordOAuthService::class, function (MockInterface $mock) use ($discordUser): void {
            $mock->shouldReceive('getUser')
                ->once()
                ->withNoArgs()
                ->andReturn($discordUser);
        });

        $this->mock(DiscordGuildMembershipService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('checkMembership')
                ->once()
                ->with('discord-user-7')
                ->andReturn(false);
        });

        $this->mock(DiscordUserSyncService::class, function (MockInterface $mock): void {
            $mock->shouldNotReceive('syncBasicUser');
        });

        $response = $this->get('/auth/discord/callback');

        $response->assertRedirect('/login?error=not_in_guild');
    }

    public function test_discord_callback_redirects_to_verify_when_guild_check_is_unavailable(): void
    {
        $discordUser = $this->fakeDiscordUser('discord-user-8', 'Discord User', 'Discord Nick');

        $this->mock(DiscordOAuthService::class, function (MockInterface $mock) use ($discordUser): void {
            $mock->shouldReceive('getUser')
                ->once()
                ->withNoArgs()
                ->andReturn($discordUser);
        });

        $this->mock(DiscordGuildMembershipService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('checkMembership')
                ->once()
                ->with('discord-user-8')
                ->andReturn(null);
        });

        $this->mock(DiscordUserSyncService::class, function (MockInterface $mock): void {
            $mock->shouldNotReceive('syncBasicUser');
        });

        $response = $this->get('/auth/discord/callback');

        $response->assertRedirect('/login?error=discord_check_unavailable');
    }

    public function test_discord_callback_rejects_code_without_session_state(): void
    {
        $discordHttp = $this->fakeDiscordOAuthProvider();

        $response = $this->get('/auth/discord/callback?code=attacker-code');

        $response->assertRedirect(route('login', ['error' => 'oauth']));
        $this->assertGuest();
        $this->assertSame(2, $discordHttp->count(), 'The OAuth code must not be exchanged without a valid state.');
    }

    public function test_discord_callback_rejects_code_with_mismatched_state(): void
    {
        $discordHttp = $this->fakeDiscordOAuthProvider();

        $response = $this
            ->withSession(['state' => 'victim-session-state'])
            ->get('/auth/discord/callback?code=attacker-code&state=attacker-state');

        $response->assertRedirect(route('login', ['error' => 'oauth']));
        $this->assertGuest();
        $this->assertSame(2, $discordHttp->count(), 'The OAuth code must not be exchanged with a mismatched state.');
    }

    public function test_discord_callback_logs_in_when_state_matches_session(): void
    {
        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'discord_id' => 'discord-user-state',
        ]);

        $discordHttp = $this->fakeDiscordOAuthProvider('discord-user-state');

        $this->mock(DiscordGuildMembershipService::class, function (MockInterface $mock): void {
            $mock->shouldReceive('checkMembership')
                ->once()
                ->with('discord-user-state')
                ->andReturn(true);
        });

        $response = $this
            ->withSession(['state' => 'browser-session-state'])
            ->get('/auth/discord/callback?code=valid-code&state=browser-session-state');

        $response->assertRedirect(route('login'));
        $this->assertAuthenticatedAs($user);
        $this->assertSame(0, $discordHttp->count());
    }

    public function test_discord_redirect_stores_state_in_session(): void
    {
        $this->fakeDiscordOAuthProvider();

        $response = $this->get('/auth/discord');

        $state = session('state');
        $this->assertIsString($state);
        $this->assertNotSame('', $state);
        $this->assertStringContainsString('state='.$state, $response->headers->get('Location'));
    }

    /**
     * Swap the Discord Socialite driver for the real provider backed by a
     * queued Guzzle handler holding the token and user responses.
     */
    private function fakeDiscordOAuthProvider(string $discordId = 'discord-attacker'): MockHandler
    {
        config([
            'services.discord.client_id' => 'test-client-id',
            'services.discord.client_secret' => 'test-client-secret',
            'services.discord.redirect' => 'http://localhost/auth/discord/callback',
        ]);

        $handler = new MockHandler([
            new GuzzleResponse(200, [], json_encode([
                'access_token' => 'discord-access-token',
                'token_type' => 'Bearer',
                'scope' => 'identify guilds',
            ])),
            new GuzzleResponse(200, [], json_encode([
                'id' => $discordId,
                'username' => 'discord-user',
                'discriminator' => '0',
                'global_name' => 'Discord User',
                'avatar' => null,
            ])),
        ]);

        Socialite::extend('discord', function ($app) use ($handler) {
            return Socialite::buildProvider(DiscordProvider::class, $app['config']['services.discord'])
                ->setHttpClient(new GuzzleClient(['handler' => HandlerStack::create($handler)]));
        });
        Socialite::forgetDrivers();

        return $handler;
    }

    private function fakeDiscordUser(string $id, string $name, ?string $nickname = null): object
    {
        return new class($id, $name, $nickname) {
            public function __construct(
                private readonly string $id,
                private readonly string $name,
                private readonly ?string $nickname,
            ) {}

            public function getId(): string
            {
                return $this->id;
            }

            public function getName(): string
            {
                return $this->name;
            }

            public function getNickname(): ?string
            {
                return $this->nickname;
            }
        };
    }

    protected function rsiProfileHtml(?string $orgSid, string $bio): string
    {
        $mainOrg = $orgSid === null
            ? '<div class="main-org right-col visibility-"><div class="inner-bg clearfix"><div class="empty">NO MAIN ORG FOUND IN PUBLIC RECORDS</div></div></div>'
            : <<<HTML
                <div class="main-org right-col visibility-V">
                    <div class="inner-bg clearfix">
                        <div class="thumb"><a href="/orgs/{$orgSid}"><img src="/media/logo.png" /></a></div>
                        <div class="info">
                            <p class="entry"><a href="/orgs/{$orgSid}" class="value">Org {$orgSid}</a></p>
                            <p class="entry"><span class="label">Spectrum Identification (SID)</span><strong class="value">{$orgSid}</strong></p>
                            <p class="entry"><span class="label">Organization rank</span><strong class="value">Member</strong></p>
                        </div>
                    </div>
                </div>
                HTML;

        return <<<HTML
            <html><body>
                <div id="public-profile">
                    <div class="profile left-col"><div class="info"><p class="entry"><strong class="value">PilotHandle</strong></p></div></div>
                    {$mainOrg}
                    <div class="entry bio"><span class="label">Bio</span><div class="value">{$bio}</div></div>
                </div>
            </body></html>
            HTML;
    }
}
