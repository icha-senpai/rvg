<script setup>
import { Head, Link, useForm, usePage } from '@inertiajs/vue3'
import HorizonBadge from '@/Components/HorizonBadge.vue'
import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonContainer from '@/Components/HorizonContainer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'
import HorizonSelect from '@/Components/HorizonSelect.vue'

const props = defineProps({
  submission: { type: Object, required: true },
  replies: { type: Object, required: true },
  statusOptions: { type: Array, required: true },
  links: { type: Object, required: true },
})
const page = usePage()
const kinds = {
  bug_report: { label: 'Bug Report', details: { steps: 'Steps to reproduce', expected: 'Expected result', page: 'Page or URL' } },
  operation_idea: { label: 'Operation Idea', details: { gameplay_type: 'Gameplay type', start_location: 'Rally point', operation_location: 'Operation location' } },
  website_idea: { label: 'Website Idea', details: { benefit: 'Why it would help', page: 'Related page or URL' } },
}
const kind = kinds[props.submission.kind]
const titleCase = value => value.replaceAll('_', ' ').replace(/^./, character => character.toUpperCase())
const statusForm = useForm({ status: props.submission.status })
const replyForm = useForm({ body: '' })
const formatTime = value => new Date(value).toLocaleString()
</script>

<template>
  <Head :title="kind.label" />
  <HorizonContainer class="!px-3 !py-5 sm:!px-6 md:!py-8">
    <div class="mx-auto max-w-5xl space-y-4">
      <nav aria-label="Feedback navigation" class="flex flex-wrap gap-2 text-sm">
        <Link :href="links.index" class="hz-btn hz-btn-sm hz-btn-ghost">My Submissions</Link>
        <Link v-if="links.inbox" :href="links.inbox" class="hz-btn hz-btn-sm hz-btn-ghost">Review Inbox</Link>
      </nav>
      <header class="hz-surface-welcome space-y-3 rounded-md border border-white/[0.08] p-4 sm:p-6">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <p class="text-xs font-bold uppercase tracking-widest text-text-secondary">{{ kind.label }} #{{ submission.id }}</p>
          <HorizonBadge variant="muted">{{ titleCase(submission.status) }}</HorizonBadge>
        </div>
        <h1 class="break-words text-2xl font-black text-horizon-white md:text-3xl">{{ submission.title }}</h1>
        <p class="text-sm text-text-secondary">Submitted by {{ submission.author }}</p>
        <p class="whitespace-pre-wrap wrap-anywhere text-sm leading-7 text-text-primary">{{ submission.body }}</p>
        <dl class="grid gap-x-5 gap-y-3 sm:grid-cols-2">
          <template v-for="(label, key) in kind.details" :key="key">
            <div v-if="submission.details[key]" class="min-w-0">
              <dt class="text-xs font-bold uppercase tracking-wider text-text-secondary">{{ label }}</dt>
              <dd class="mt-1 whitespace-pre-wrap wrap-anywhere text-sm text-text-primary">{{ submission.details[key] }}</dd>
            </div>
          </template>
        </dl>
        <div v-if="submission.details.roles?.length" class="space-y-2">
          <h2 class="text-sm font-bold text-horizon-white">Suggested Roles</h2>
          <ul class="flex flex-wrap gap-2">
            <li v-for="role in submission.details.roles" :key="role.role_display_name" class="max-w-full wrap-anywhere rounded-md border border-white/10 px-3 py-1 text-sm text-text-secondary">
              {{ role.role_display_name }} · {{ role.capacity }} {{ role.capacity === 1 ? 'slot' : 'slots' }}
            </li>
          </ul>
        </div>
      </header>

      <section v-if="statusOptions.length || submission.has_operation" aria-label="Review and operation status" class="hz-surface-welcome space-y-3 rounded-md border border-white/[0.08] p-4">
        <form v-if="links.review" class="flex flex-wrap items-end gap-3" @submit.prevent="statusForm.patch(links.review, { preserveScroll: true })">
          <HorizonSelect v-model="statusForm.status" class="w-full sm:w-48" label="Review status" :options="statusOptions.map(value => ({ value, label: titleCase(value) }))" />
          <HorizonButton type="submit" size="sm" variant="outline" :disabled="statusForm.processing || statusForm.status === submission.status">Update Status</HorizonButton>
          <p v-if="statusForm.errors.status" role="alert" class="text-sm text-red-300">{{ statusForm.errors.status }}</p>
        </form>
        <Link v-if="links.draft" :href="links.draft" class="hz-btn hz-btn-sm hz-btn-primary">Create Operation Draft</Link>
        <template v-else-if="submission.has_operation">
          <p class="text-sm font-semibold text-text-primary">An operation was created from this idea.</p>
          <Link v-if="submission.operation_url" :href="submission.operation_url" class="hz-btn hz-btn-sm hz-btn-ghost">Open Linked Operation</Link>
        </template>
      </section>

      <section aria-label="Replies" class="hz-surface-welcome space-y-4 rounded-md border border-white/[0.08] p-4 sm:p-6">
        <h2 class="hz-title-lg">Replies</h2>
        <p v-if="page.props.flash?.success" role="status" class="text-sm text-emerald-300">{{ page.props.flash.success }}</p>
        <form class="space-y-2" @submit.prevent="replyForm.post(links.reply, { onSuccess: () => replyForm.reset() })">
          <HorizonInput v-model="replyForm.body" type="textarea" label="Your reply" aria-label="Your reply" maxlength="5000" />
          <p v-if="replyForm.errors.body" role="alert" class="text-sm text-red-300">{{ replyForm.errors.body }}</p>
          <HorizonButton type="submit" size="sm" :disabled="replyForm.processing || !replyForm.body.trim()">Post Reply</HorizonButton>
        </form>
        <p v-if="!replies.data.length" class="text-sm text-text-secondary">No replies yet.</p>
        <ol v-else class="space-y-2">
          <li v-for="reply in replies.data" :key="reply.id" class="hz-surface-soft rounded-md p-3">
            <div class="flex flex-wrap justify-between gap-2">
              <span class="text-sm font-bold text-horizon-white">{{ reply.author }}</span>
              <time :datetime="reply.created_at" class="text-xs text-text-secondary">{{ formatTime(reply.created_at) }}</time>
            </div>
            <p class="mt-2 whitespace-pre-wrap wrap-anywhere text-sm leading-6 text-text-primary">{{ reply.body }}</p>
          </li>
        </ol>
        <nav v-if="replies.last_page > 1" aria-label="Reply pages" class="flex items-center justify-between gap-2 text-xs text-text-secondary">
          <Link v-if="replies.prev_page_url" :href="replies.prev_page_url" class="hz-btn hz-btn-sm hz-btn-ghost">Newer</Link>
          <span>Page {{ replies.current_page }} of {{ replies.last_page }}</span>
          <Link v-if="replies.next_page_url" :href="replies.next_page_url" class="hz-btn hz-btn-sm hz-btn-ghost">Older</Link>
        </nav>
      </section>
    </div>
  </HorizonContainer>
</template>
