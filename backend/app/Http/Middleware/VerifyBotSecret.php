<?php

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;

class VerifyBotSecret
{
    public function handle(Request $request, Closure $next)
    {
        $configured = config('services.discord.bot_secret');
        $provided = $request->header('X-Bot-Secret');

        if (! is_string($configured) || $configured === ''
            || ! is_string($provided)
            || ! hash_equals($configured, $provided)) {
            return response()->json([
                'error' => 'Invalid bot secret'
            ], 401);
        }

        return $next($request);
    }
}
