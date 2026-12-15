<?php

namespace Tests\Feature;

use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class ExampleTest extends TestCase
{
    public function test_home_is_public_and_the_portal_requires_login(): void
    {
        $response = $this->get('/');

        $response->assertOk()->assertInertia(fn (Assert $page) => $page->component('PublicTest'));
        $this->get('/publictest')->assertRedirect('/');
        $this->get('/portal')->assertRedirect('/login');
    }
}
