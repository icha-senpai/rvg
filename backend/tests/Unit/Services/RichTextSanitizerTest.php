<?php

namespace Tests\Unit\Services;

use App\Services\RichTextSanitizer;
use Tests\TestCase;

class RichTextSanitizerTest extends TestCase
{
    public function test_relative_links_and_images_are_kept_but_scheme_urls_are_dropped(): void
    {
        $clean = app(RichTextSanitizer::class)->sanitize(
            '<p><a href="./checklist">a</a><a href="javascript:alert(1)">b</a><a href="java&#58;script:alert(1)">c</a>'
            . '<img src="images/map.png"><img src="data:image/png;base64,AA"></p>'
        );

        $this->assertStringContainsString('href="./checklist"', $clean);
        $this->assertStringContainsString('src="images/map.png"', $clean);
        $this->assertStringNotContainsString('javascript', $clean);
        $this->assertStringNotContainsString('script:', $clean);
        $this->assertStringNotContainsString('data:', $clean);
    }

    public function test_ordered_list_start_is_kept_only_when_numeric(): void
    {
        $sanitizer = app(RichTextSanitizer::class);

        $this->assertSame('<ol start="5"><li>x</li></ol>', $sanitizer->sanitize('<ol start="5" onclick="alert(1)"><li>x</li></ol>'));
        $this->assertSame('<ol><li>x</li></ol>', $sanitizer->sanitize('<ol start="x"><li>x</li></ol>'));
    }
}
