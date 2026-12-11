<?php

namespace App\Http\Controllers\Api\v1;

use App\Helpers\ApiResponse;
use App\Http\Controllers\Controller;
use App\Models\User;

/**
 * Bot-facing endpoint for looking up the application's identity data for a
 * Discord user id.
 */
class DiscordIdentityController extends Controller
{
    /**
     * Return the stored Discord/RSI identity payload for a Discord id. The
     * route is guarded by the VerifyBotSecret middleware.
     */
    public function show(string $discordId)
    {
        $user = User::where('discord_id', $discordId)->first();

        if (! $user) {
            return ApiResponse::success(null, null);
        }

        return ApiResponse::success(
            null,
            [
                'discord_id'   => $user->discord_id,
                'rsi_handle'   => $user->rsi_handle,
                'rsi_verified' => ! is_null($user->rsi_verified_at),
            ]
        );
    }
}
