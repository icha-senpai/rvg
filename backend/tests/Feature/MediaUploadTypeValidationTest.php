<?php

namespace Tests\Feature;

use App\Domain\Media\Actions\UploadMedia;
use App\Models\Media;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;
use Tests\TestCase;

class MediaUploadTypeValidationTest extends TestCase
{
    use RefreshDatabase;

    private const GIF_HTML_POLYGLOT = "GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;<script>alert(document.cookie)</script>";

    protected function setUp(): void
    {
        parent::setUp();

        Storage::fake('public');
    }

    public function test_web_upload_rejects_image_polyglot_with_html_or_php_extension(): void
    {
        $user = $this->verifiedMember();

        foreach (['x.html' => 'text/html', 'x.php' => 'application/x-php', 'x.svg' => 'image/svg+xml'] as $name => $clientMime) {
            $file = $this->realUpload($name, self::GIF_HTML_POLYGLOT, $clientMime);

            $this->actingAs($user)
                ->postJson(route('media.upload'), [
                    'file' => $file,
                    'collection' => Media::COLLECTION_AVATAR,
                ])
                ->assertStatus(422)
                ->assertJsonValidationErrors('file');
        }

        $this->assertSame(0, Media::query()->count());
        $this->assertSame([], Storage::disk('public')->allFiles());
    }

    public function test_api_upload_rejects_image_polyglot_with_html_extension(): void
    {
        $user = $this->verifiedMember();

        $file = $this->realUpload('x.html', self::GIF_HTML_POLYGLOT, 'text/html');

        $this->actingAs($user, 'sanctum')
            ->postJson('/api/v1/media/upload', [
                'file' => $file,
                'collection' => Media::COLLECTION_AVATAR,
            ])
            ->assertStatus(422)
            ->assertJsonValidationErrors('file');

        $this->assertSame([], Storage::disk('public')->allFiles());
    }

    public function test_web_upload_stores_valid_image_with_server_derived_extension(): void
    {
        $user = $this->verifiedMember();

        $this->actingAs($user)
            ->postJson(route('media.upload'), [
                'file' => UploadedFile::fake()->image('avatar.png', 10, 10),
                'collection' => Media::COLLECTION_AVATAR,
            ])
            ->assertCreated();

        $media = Media::query()->sole();

        $this->assertSame('image/png', $media->mime_type);
        $this->assertStringEndsWith('.png', $media->path);
        Storage::disk('public')->assertExists($media->path);
    }

    public function test_upload_action_names_file_from_server_detected_mime_not_client_extension(): void
    {
        $user = $this->verifiedMember();

        $file = $this->realUpload('x.php', self::GIF_HTML_POLYGLOT, 'application/x-php');

        $media = (new UploadMedia())->execute($file, $user, Media::COLLECTION_AVATAR);

        $this->assertSame('image/gif', $media->mime_type);
        $this->assertStringEndsWith('.gif', $media->path);
        $this->assertStringNotContainsString('.php', $media->path);
    }

    public function test_upload_action_rejects_when_server_mime_is_not_allowed_even_if_client_claims_image(): void
    {
        $user = $this->verifiedMember();

        $file = $this->realUpload('x.png', '<?php echo "pwned"; ?>', 'image/png');

        try {
            (new UploadMedia())->execute($file, $user, Media::COLLECTION_AVATAR);
            $this->fail('Expected the upload to be rejected.');
        } catch (ValidationException $exception) {
            $this->assertArrayHasKey('file', $exception->errors());
        }

        $this->assertSame([], Storage::disk('public')->allFiles());
    }

    private function realUpload(string $clientName, string $content, string $clientMime): UploadedFile
    {
        $path = tempnam(sys_get_temp_dir(), 'upload');
        file_put_contents($path, $content);

        return new UploadedFile($path, $clientName, $clientMime, null, true);
    }

    private function verifiedMember(): User
    {
        return User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
            'rsi_handle' => 'UploaderPilot',
        ]);
    }
}
