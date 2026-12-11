<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Config;
use PHPUnit\Framework\Attributes\DataProvider;
use Tests\TestCase;

class BotSecretMiddlewareTest extends TestCase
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
    public function test_rejects_requests_without_header_when_secret_is_blank(?string $configured): void
    {
        Config::set('services.discord.bot_secret', $configured);
        $user = User::factory()->create(['discord_id' => 'discord-123']);

        $this->getJson('/api/v1/bot/users/'.$user->discord_id)->assertUnauthorized();
        $this->postJson('/api/v1/bot/promotions/messages/msg-1/finalize-accept', [
            'discord_id' => $user->discord_id,
        ])->assertUnauthorized();
    }

    #[DataProvider('blankSecrets')]
    public function test_rejects_requests_with_empty_header_when_secret_is_blank(?string $configured): void
    {
        Config::set('services.discord.bot_secret', $configured);
        $user = User::factory()->create(['discord_id' => 'discord-123']);

        $this->withHeaders(['X-Bot-Secret' => ''])
            ->getJson('/api/v1/bot/users/'.$user->discord_id)
            ->assertUnauthorized();
        $this->withHeaders(['X-Bot-Secret' => ''])
            ->postJson('/api/v1/bot/promotions/messages/msg-1/finalize-accept', [
                'discord_id' => $user->discord_id,
            ])
            ->assertUnauthorized();
    }

    public function test_rejects_wrong_or_missing_header_when_secret_is_set(): void
    {
        Config::set('services.discord.bot_secret', 'test-bot-secret');
        $user = User::factory()->create(['discord_id' => 'discord-123']);

        $this->getJson('/api/v1/bot/users/'.$user->discord_id)->assertUnauthorized();
        $this->withHeaders(['X-Bot-Secret' => ''])
            ->getJson('/api/v1/bot/users/'.$user->discord_id)
            ->assertUnauthorized();
        $this->withHeaders(['X-Bot-Secret' => 'wrong-secret'])
            ->getJson('/api/v1/bot/users/'.$user->discord_id)
            ->assertUnauthorized();
    }

    public function test_accepts_matching_header_when_secret_is_set(): void
    {
        Config::set('services.discord.bot_secret', 'test-bot-secret');
        $user = User::factory()->create(['discord_id' => 'discord-123']);

        $this->withHeaders(['X-Bot-Secret' => 'test-bot-secret'])
            ->getJson('/api/v1/bot/users/'.$user->discord_id)
            ->assertOk();
    }
}
