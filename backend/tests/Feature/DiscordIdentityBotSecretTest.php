<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Config;
use PHPUnit\Framework\Attributes\DataProvider;
use Tests\TestCase;

class DiscordIdentityBotSecretTest extends TestCase
{
    use RefreshDatabase;

    public static function blankSecrets(): array
    {
        return [
            'null' => [null],
            'empty string' => [''],
        ];
    }

    #[DataProvider('blankSecrets')]
    public function test_rejects_headerless_request_when_credentials_are_blank(?string $configured): void
    {
        Config::set('services.discord.bot_token', $configured);
        Config::set('services.discord.bot_secret', $configured);
        $user = $this->verifiedUser();

        $this->getJson('/api/v1/discord/identity/'.$user->discord_id)
            ->assertUnauthorized()
            ->assertJsonMissingPath('data');

        $this->withHeaders(['X-BOT-TOKEN' => '', 'X-Bot-Secret' => ''])
            ->getJson('/api/v1/discord/identity/'.$user->discord_id)
            ->assertUnauthorized()
            ->assertJsonMissingPath('data');
    }

    public function test_discord_bot_token_is_not_accepted_as_a_credential(): void
    {
        Config::set('services.discord.bot_token', 'real-discord-bot-token');
        Config::set('services.discord.bot_secret', 'test-bot-secret');
        $user = $this->verifiedUser();

        $this->withHeaders(['X-BOT-TOKEN' => 'real-discord-bot-token'])
            ->getJson('/api/v1/discord/identity/'.$user->discord_id)
            ->assertUnauthorized();

        $this->withHeaders(['X-Bot-Secret' => 'wrong-secret'])
            ->getJson('/api/v1/discord/identity/'.$user->discord_id)
            ->assertUnauthorized();
    }

    public function test_returns_identity_with_matching_bot_secret(): void
    {
        Config::set('services.discord.bot_secret', 'test-bot-secret');
        $user = $this->verifiedUser();

        $this->withHeaders(['X-Bot-Secret' => 'test-bot-secret'])
            ->getJson('/api/v1/discord/identity/'.$user->discord_id)
            ->assertOk()
            ->assertJsonPath('data.discord_id', 'discord-123')
            ->assertJsonPath('data.rsi_handle', 'MalloryTarget')
            ->assertJsonPath('data.rsi_verified', true);
    }

    private function verifiedUser(): User
    {
        return User::factory()->create([
            'discord_id' => 'discord-123',
            'rsi_handle' => 'MalloryTarget',
            'rsi_verified_at' => now(),
        ]);
    }
}
