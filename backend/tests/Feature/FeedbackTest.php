<?php

namespace Tests\Feature;

use App\Domain\Operations\Events\OperationPublished;
use App\Http\Middleware\ForceDiscordAuth;
use App\Models\FeedbackSubmission;
use App\Models\Operation;
use App\Models\Role;
use App\Models\User;
use Database\Seeders\RoleAndPermissionSeeder;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Event;
use Inertia\Testing\AssertableInertia as Assert;
use Tests\TestCase;

class FeedbackTest extends TestCase
{
    use RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();
        $this->seed(RoleAndPermissionSeeder::class);
    }

    public function test_only_the_submitter_and_directors_can_read_and_reply_to_bug_reports(): void
    {
        $member = $this->member();
        $this->actingAs($member)->post('/portal/feedback', [
            'kind' => 'bug_report',
            'title' => 'Private bug',
            'body' => 'The editor would not save.',
            'steps' => 'Open the editor and save.',
            'status' => 'resolved',
        ])->assertSessionHasNoErrors();
        $feedback = FeedbackSubmission::sole();
        $url = "/portal/feedback/{$feedback->id}";
        $this->assertSame('submitted', $feedback->status);
        $this->get($url)->assertOk();
        $this->patch("$url/status", ['status' => 'resolved'])->assertForbidden();
        $this->get('/portal/feedback?view=inbox')->assertForbidden();

        foreach (['member', 'lieutenant', 'commander', 'admiral'] as $role) {
            $this->actingAs($this->member($role))->get($url)->assertForbidden();
            $this->post("$url/replies", ['body' => 'Unauthorized reply'])->assertForbidden();
        }

        $this->actingAs($this->member('commander'))
            ->get('/portal/feedback?view=inbox')
            ->assertInertia(fn (Assert $page) => $page->has('submissions.data', 0));
        $this->get('/portal/feedback?view=inbox&kind=bug_report')->assertForbidden();

        foreach (['tech_director', 'director'] as $role) {
            $this->actingAs($this->member($role))->get($url)->assertOk();
            $this->post("$url/replies", ['body' => "Reply from $role"])->assertRedirect($url);
        }

        $this->patch("$url/status", ['status' => 'resolved'])->assertRedirect($url);
        $this->actingAs($member)->get($url)->assertInertia(fn (Assert $page) => $page
            ->where('submission.status', 'resolved')->has('replies.data', 2)->has('statusOptions', 0));
    }

    public function test_commander_can_transfer_an_idea_to_one_private_draft_without_publishing(): void
    {
        Event::fake([OperationPublished::class]);
        $member = $this->member();
        $idea = [
            'kind' => 'operation_idea',
            'title' => 'Convoy rehearsal',
            'body' => 'Practice escort and recovery.',
            'gameplay_type' => 'Escort',
            'start_location' => 'Stanton / Hurston / Everus Harbor',
            'operation_location' => 'Hurston',
            'roles' => [['role_display_name' => 'Escort pilot', 'capacity' => 3]],
        ];
        foreach ([null, 'Somewhere custom'] as $location) {
            $this->actingAs($member)->post('/portal/feedback', [...$idea, 'start_location' => $location])
                ->assertSessionHasErrors('start_location');
        }
        $this->actingAs($member)->post('/portal/feedback', $idea)->assertSessionHasNoErrors();
        $feedback = FeedbackSubmission::sole();
        $url = "/portal/feedback/{$feedback->id}";
        $draftUrl = "$url/operation-draft";
        $data = [
            'title' => 'Convoy rehearsal',
            'operation_type' => 'operation',
            'visibility' => 'open',
            'starts_at' => now()->addDay()->toDateTimeString(),
            'extended_description' => $feedback->body,
            ...$feedback->details,
            'status' => 'published',
        ];

        $this->get($draftUrl)->assertForbidden();
        $this->post($draftUrl, $data)->assertForbidden();
        $this->actingAs($this->member('cit'))->get($url)->assertForbidden();
        $this->actingAs($this->member('commander'))->get($draftUrl)
            ->assertInertia(fn (Assert $page) => $page
                ->component('Operations/Components/MissionEditorForm')
                ->where('ideaDraft.defaults.title', 'Convoy rehearsal')
                ->where('ideaDraft.defaults.extended_description', 'Practice escort and recovery.')
                ->where('ideaDraft.defaults.start_location', 'Stanton / Hurston / Everus Harbor')
                ->where('ideaDraft.defaults.roles.0.capacity', 3)
                ->missing('ideaDraft.defaults.starts_at'));
        foreach ([null, 'Somewhere custom'] as $location) {
            $this->post($draftUrl, [...$data, 'start_location' => $location])->assertSessionHasErrors('start_location');
        }
        $this->post($draftUrl, $data)->assertSessionHasNoErrors()->assertRedirect($url);
        $this->actingAs($this->member('admiral'))->post($draftUrl, $data)->assertRedirect($url);

        $operation = Operation::sole();
        $this->assertSame('draft', $operation->status);
        $this->assertSame('Stanton / Hurston / Everus Harbor', $operation->start_location);
        $this->assertSame(3, $operation->roles()->sole()->capacity);
        $this->assertSame($operation->id, $feedback->fresh()->operation_id);
        Event::assertNotDispatched(OperationPublished::class);

        $this->actingAs($member)->get($url)->assertInertia(fn (Assert $page) => $page
            ->where('submission.status', 'planned')
            ->where('submission.has_operation', true)
            ->where('submission.operation_url', null));
        $this->get("/portal/operations/{$operation->id}")->assertForbidden();
        $this->withToken($member->createToken('feedback-test')->plainTextToken)
            ->getJson("/api/v1/operations/{$operation->id}")->assertForbidden();
        $this->getJson('/api/v1/operations?status=all')->assertOk()->assertJsonCount(0, 'data');
        $this->flushHeaders();
        $this->actingAs($this->member('lieutenant'))->get('/portal/operations/dashboard?status=draft')
            ->assertInertia(fn (Assert $page) => $page->has('operations.data', 0));

        auth()->guard('web')->logout();
        auth()->forgetGuards();
        $this->get("/portal/operations/{$operation->id}/calendar")->assertRedirect('/login');
        $this->withoutMiddleware(ForceDiscordAuth::class)
            ->get("/portal/operations/{$operation->id}/calendar")->assertForbidden();
    }

    public function test_website_ideas_have_a_private_thread_and_director_only_review(): void
    {
        $member = $this->member();
        $this->actingAs($member)->post('/portal/feedback', [
            'kind' => 'website_idea',
            'title' => 'Remember directory filters',
            'body' => 'Keep the selected region when I return to the directory.',
            'benefit' => 'Members can pick up where they left off.',
            'page' => '/portal/members',
            'operation_location' => 'Should not be stored',
        ])->assertSessionHasNoErrors();
        $idea = FeedbackSubmission::sole();
        $url = "/portal/feedback/{$idea->id}";
        $this->assertArrayNotHasKey('operation_location', $idea->details);

        $this->get("$url")->assertInertia(fn (Assert $page) => $page
            ->where('submission.kind', 'website_idea')
            ->where('submission.details.benefit', 'Members can pick up where they left off.')
            ->where('submission.details.page', '/portal/members')
            ->where('links.draft', null)
            ->where('links.review', null));
        $this->patch("$url/status", ['status' => 'implemented'])->assertForbidden();
        $this->actingAs($this->member('commander'))->get($url)->assertForbidden();
        $this->get('/portal/feedback?view=inbox&kind=website_idea')->assertForbidden();
        $this->post("$url/replies", ['body' => 'Unauthorized'])->assertForbidden();

        foreach (['director', 'tech_director'] as $role) {
            $this->actingAs($this->member($role))->get($url)->assertOk();
            $this->get("$url/operation-draft")->assertForbidden();
        }
        $this->post("$url/replies", ['body' => 'This is ready to use.'])->assertRedirect($url);
        $this->patch("$url/status", ['status' => 'implemented'])->assertRedirect($url);
        $this->get('/portal/feedback?view=inbox&kind=website_idea&status=implemented')
            ->assertInertia(fn (Assert $page) => $page
                ->has('submissions.data', 1)
                ->where('submissions.data.0.id', $idea->id));
        $this->actingAs($member)->get($url)->assertInertia(fn (Assert $page) => $page
            ->where('submission.status', 'implemented')
            ->where('replies.data.0.body', 'This is ready to use.'));
    }

    public function test_unread_replies_are_scoped_to_each_viewer_and_clear_when_opened(): void
    {
        $member = $this->member();
        $director = $this->member('director');
        $techDirector = $this->member('tech_director');
        $commander = $this->member('commander');
        $this->actingAs($member)->post('/portal/feedback', [
            'kind' => 'bug_report',
            'title' => 'Missing title',
            'body' => 'The title disappeared.',
        ])->assertSessionHasNoErrors();
        $url = '/portal/feedback/'.FeedbackSubmission::sole()->id;

        $this->post("$url/replies", ['body' => 'One more detail.'])->assertRedirect($url);
        $this->get('/portal/feedback')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.mine', false)->where('submissions.data.0.has_unread_replies', false));
        $this->actingAs($commander)->get('/portal/feedback')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.inbox', false));
        $this->get($url)->assertForbidden();

        $this->actingAs($director)->get('/portal/feedback?view=inbox')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.inbox', true)->where('submissions.data.0.has_unread_replies', true));
        $this->get($url)->assertInertia(fn (Assert $page) => $page->where('unreadFeedback.inbox', false));
        $this->actingAs($techDirector)->get('/portal/feedback?view=inbox')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.inbox', true));

        $this->actingAs($director)->post("$url/replies", ['body' => 'Thanks, we found it.'])->assertRedirect($url);
        $this->get('/portal/feedback?view=inbox')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.inbox', false)->where('submissions.data.0.has_unread_replies', false));
        $this->actingAs($member)->get('/portal/feedback')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.mine', true)->where('submissions.data.0.has_unread_replies', true));
        $this->get($url)->assertInertia(fn (Assert $page) => $page->where('unreadFeedback.mine', false));
        $this->get('/portal/feedback')->assertInertia(fn (Assert $page) => $page
            ->where('unreadFeedback.mine', false)->where('submissions.data.0.has_unread_replies', false));
    }

    private function member(string $role = 'member'): User
    {
        $user = User::factory()->create([
            'global_status' => User::STATUS_ACTIVE,
            'rsi_verified_at' => now(),
        ]);
        $user->roles()->attach(Role::where('slug', $role)->sole());

        return $user;
    }
}
