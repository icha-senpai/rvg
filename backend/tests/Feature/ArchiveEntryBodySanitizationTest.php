<?php

namespace Tests\Feature;

use App\Models\ArchiveCategory;
use App\Models\ArchiveEntry;
use App\Models\ArchiveTopic;
use App\Models\Role;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class ArchiveEntryBodySanitizationTest extends TestCase
{
    use RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();

        $this->withoutVite();
    }

    private const MALICIOUS_BODY = '<p>Briefing</p><img src=x onerror=alert(1)><script>alert(2)</script>'
        . '<a href="javascript:alert(3)">link</a><p onclick="alert(4)">Click</p>'
        . '<iframe src="https://evil.example"></iframe><svg onload=alert(5)></svg>';

    public function test_topic_entry_body_is_sanitized_on_create_and_update(): void
    {
        $admin = $this->adminUser();
        $topic = $this->archiveTopic();

        $this
            ->actingAs($admin)
            ->post(route('admin.archive.topics.entries.store', $topic), $this->entryPayload('entry-one'))
            ->assertRedirect(route('admin.archive.topics.entries.index', $topic));

        $entry = ArchiveEntry::query()->where('slug', 'entry-one')->firstOrFail();
        $this->assertBodyIsSafe($entry->body);
        $this->assertStringStartsWith('<p>Briefing</p>', $entry->body);
        $this->assertStringContainsString('<p>Click</p>', $entry->body);

        $this
            ->actingAs($admin)
            ->put(route('admin.archive.topics.entries.update', [$topic, $entry]), $this->entryPayload('entry-one'))
            ->assertRedirect(route('admin.archive.topics.entries.index', $topic));

        $this->assertBodyIsSafe($entry->fresh()->body);
    }

    public function test_category_entry_body_is_sanitized_on_create_and_update(): void
    {
        $admin = $this->adminUser();
        $category = $this->archiveCategory();

        $this
            ->actingAs($admin)
            ->post(route('admin.archive.categories.entries.store', $category), $this->entryPayload('direct-one'))
            ->assertRedirect(route('admin.archive.categories.entries.index', $category));

        $entry = ArchiveEntry::query()->where('slug', 'direct-one')->firstOrFail();
        $this->assertBodyIsSafe($entry->body);

        $this
            ->actingAs($admin)
            ->put(route('admin.archive.categories.entries.update', [$category, $entry]), $this->entryPayload('direct-one'))
            ->assertRedirect(route('admin.archive.categories.entries.index', $category));

        $this->assertBodyIsSafe($entry->fresh()->body);
    }

    public function test_previously_stored_unsafe_body_is_sanitized_when_rendered(): void
    {
        $member = $this->adminUser();
        $topic = $this->archiveTopic(['slug' => 'regulations']);

        ArchiveEntry::create([
            'archive_topic_id' => $topic->id,
            'title' => 'Legacy Entry',
            'slug' => 'legacy-entry',
            'excerpt' => null,
            'body' => self::MALICIOUS_BODY,
            'sort_order' => 0,
            'minimum_rank_level' => null,
            'is_published' => true,
            'published_at' => now()->subMinute(),
        ]);

        $this
            ->actingAs($member)
            ->get('/portal/archive/regulations/legacy-entry')
            ->assertOk()
            ->assertInertia(fn (Assert $page) => $page
                ->component('Archive/Entry')
                ->where('entry.body', function ($body) {
                    $this->assertBodyIsSafe($body);

                    return str_contains($body, '<p>Briefing</p>');
                })
            );
    }

    private function assertBodyIsSafe(?string $body): void
    {
        $this->assertNotNull($body);
        $this->assertDoesNotMatchRegularExpression('/\son[a-z]+\s*=/i', $body);
        $this->assertStringNotContainsStringIgnoringCase('<script', $body);
        $this->assertStringNotContainsStringIgnoringCase('<iframe', $body);
        $this->assertStringNotContainsStringIgnoringCase('<svg', $body);
        $this->assertStringNotContainsStringIgnoringCase('javascript:', $body);
    }

    private function entryPayload(string $slug): array
    {
        return [
            'title' => 'Entry ' . $slug,
            'slug' => $slug,
            'excerpt' => 'Entry excerpt.',
            'body' => self::MALICIOUS_BODY,
            'banner_image_path' => null,
            'sort_order' => 0,
            'minimum_rank_level' => 1,
            'is_published' => true,
            'tag_ids' => [],
        ];
    }

    private function adminUser(): User
    {
        $role = Role::create([
            'name' => 'Director',
            'slug' => 'director',
            'description' => 'Archive sanitization test director role.',
            'is_system' => true,
        ]);

        /** @var User $user */
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
            'rank' => 'director',
            'rank_level' => 6,
        ]);

        $user->roles()->attach($role->id);
        $user->load('roles');

        return $user;
    }

    private function archiveTopic(array $attributes = []): ArchiveTopic
    {
        return ArchiveTopic::create(array_merge([
            'archive_category_id' => $this->archiveCategory()->id,
            'title' => 'Archive Topic',
            'slug' => 'archive-topic',
            'description' => 'Test archive topic.',
            'category_label' => 'Test',
            'card_image_path' => null,
            'banner_image_path' => null,
            'sort_order' => 0,
            'minimum_rank_level' => null,
            'is_published' => true,
            'published_at' => now()->subMinute(),
        ], $attributes));
    }

    private function archiveCategory(): ArchiveCategory
    {
        return ArchiveCategory::query()->updateOrCreate(
            ['slug' => 'test'],
            ['name' => 'Test', 'slug' => 'test', 'description' => null, 'sort_order' => 0],
        );
    }
}
