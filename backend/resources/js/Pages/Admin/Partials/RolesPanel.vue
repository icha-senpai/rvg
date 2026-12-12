<template>
  <div class="space-y-4">
    <!-- Roles admin header -->
    <section class="hz-surface-welcome relative overflow-hidden rounded-md border border-white/[0.055] p-5 ">
      <div class="pointer-events-none absolute inset-0 opacity-40">
        <div class="absolute left-8 top-0 h-px w-48 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-blue)] to-transparent"></div>
        <div class="absolute bottom-0 right-10 h-px w-64 bg-gradient-to-r from-transparent via-[color:var(--horizon-sunset-magenta)] to-transparent"></div>
      </div>

      <div class="relative flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-xl font-black text-horizon-white">
            Role Registry
          </h2>

          <p class="mt-1 text-sm text-text-secondary">{{ roles.length }} {{ roles.length === 1 ? 'role' : 'roles' }}</p>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <HorizonButton
            variant="primary"
            size="sm"
            @click="openCreate"
          >
            Create Role
          </HorizonButton>
        </div>
      </div>
    </section>

    <section aria-label="Registered roles" class="hz-surface-welcome rounded-md border border-white/[0.08]">
      <div
        v-if="roles.length"
        class="divide-y divide-white/[0.08]"
      >
        <article
          v-for="role in roles"
          :key="role.id"
          class="flex flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-5"
        >
          <div class="min-w-0">
            <h3 class="break-words font-black text-horizon-white">{{ role.name }}</h3>
            <p class="mt-1 break-words text-xs text-text-secondary">{{ role.slug }} &middot; #{{ role.id }}</p>
          </div>

            <div class="flex flex-wrap gap-2">
              <HorizonButton
                size="sm"
                variant="ghost"
                :aria-label="`Edit role ${role.name}`"
                @click="openEdit(role)"
              >
                Edit
              </HorizonButton>

              <HorizonButton
                size="sm"
                variant="ghostDanger"
                :aria-label="`Delete role ${role.name}`"
                @click="deleteRole(role.id)"
              >
                Delete
              </HorizonButton>
            </div>
        </article>
      </div>

      <div
        v-else
        class="hz-surface-welcome rounded-md border border-dashed border-white/15 p-10 text-center"
      >
        <div class="text-2xl font-black text-horizon-white">
          No Roles Found
        </div>

        <p class="mx-auto mt-2 max-w-xl text-sm text-text-secondary">
          Create the first role record to begin defining access structure.
        </p>

        <HorizonButton
          class="mt-4"
          variant="primary"
          size="sm"
          @click="openCreate"
        >
          Create Role
        </HorizonButton>
      </div>
    </section>

    <HorizonDrawer v-if="modalOpen" close-label="Close role editor drawer" @close="closeModal">
      <template #header>
        <div class="text-xs font-bold uppercase tracking-[0.24em] text-[color:var(--horizon-text-secondary)]">
          {{ isEditing ? 'Edit Role' : 'Create Role' }}
        </div>

        <div class="mt-1 text-2xl font-black text-horizon-white">
          {{ isEditing ? form.name : 'New Access Role' }}
        </div>

        <p class="mt-1 text-sm text-text-secondary">
          Configure a role name and unique slug for administrative access logic.
        </p>
      </template>

      <section class="hz-surface-welcome rounded-md border border-[color:var(--horizon-sunset-blue)]/20 p-4">
        <div class="mb-4">
          <div class="text-xs font-bold uppercase tracking-[0.2em] text-text-muted">
            Role Identity
          </div>

          <p class="mt-1 text-sm text-text-secondary">
            Use a clear human-readable name and a stable machine slug.
          </p>
        </div>

        <div class="grid gap-4 md:grid-cols-2">
          <div>
            <label class="mb-1 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Role Name
            </label>
            <HorizonInput
              v-model="form.name"
              class="w-full"
            />
          </div>

          <div>
            <label class="mb-1 block text-xs font-bold uppercase tracking-[0.16em] text-text-muted">
              Slug
            </label>
            <HorizonInput
              v-model="form.slug"
              class="w-full"
            />
          </div>
        </div>
      </section>

      <template #footer>
        <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div class="text-sm text-text-secondary">
            {{ isEditing ? 'Save changes to this role record.' : 'Create a new access role.' }}
          </div>

          <div class="flex flex-wrap gap-2 sm:justify-end">
            <HorizonButton
              variant="ghost"
              size="sm"
              @click="closeModal"
            >
              Cancel
            </HorizonButton>

            <HorizonButton
              variant="primary"
              size="sm"
              @click="saveRole"
            >
              {{ isEditing ? 'Save Changes' : 'Create Role' }}
            </HorizonButton>
          </div>
        </div>
      </template>
    </HorizonDrawer>
  </div>

  <HorizonConfirmDialog
    ref="deleteConfirmDialog"
    title="Delete Role"
    confirm-label="Delete"
    cancel-label="Cancel"
    variant="danger"
    message="This action cannot be undone."
    @confirm="confirmDeleteRole"
  />
</template>

<script setup>
import { ref } from 'vue'
import { router } from '@inertiajs/vue3'
import { route } from 'ziggy-js'

import HorizonButton from '@/Components/HorizonButton.vue'
import HorizonConfirmDialog from '@/Components/HorizonConfirmDialog.vue'
import HorizonDrawer from '@/Components/HorizonDrawer.vue'
import HorizonInput from '@/Components/HorizonInput.vue'

const props = defineProps({
  roles: {
    type: Array,
    default: () => [],
  },
})

/* MODAL STATE */
const modalOpen = ref(false)
const isEditing = ref(false)

const form = ref({
  id: null,
  name: '',
  slug: '',
})

/* OPEN CREATE */
function openCreate() {
  isEditing.value = false
  modalOpen.value = true

  form.value = {
    id: null,
    name: '',
    slug: '',
  }
}

/* OPEN EDIT */
function openEdit(role) {
  isEditing.value = true
  modalOpen.value = true

  form.value = {
    id: role.id,
    name: role.name,
    slug: role.slug,
  }
}

/* CLOSE */
function closeModal() {
  modalOpen.value = false
}

/* SAVE */
function saveRole() {
  if (isEditing.value) {
    router.post(route('admin.roles.update'), form.value, {
      preserveScroll: true,
      onSuccess: () => closeModal(),
    })
  } else {
    router.post(route('admin.roles.store'), form.value, {
      preserveScroll: true,
      onSuccess: () => closeModal(),
    })
  }
}

const deleteConfirmDialog = ref(null)
const pendingDeleteRoleId = ref(null)

/* DELETE */
function deleteRole(id) {
  pendingDeleteRoleId.value = id
  deleteConfirmDialog.value?.show()
}

function confirmDeleteRole({ close }) {
  const id = pendingDeleteRoleId.value

  if (!id) {
    close()
    return
  }

  router.post(route('admin.roles.delete'), { id }, {
    preserveScroll: true,
    onSuccess: () => {
      close()
      pendingDeleteRoleId.value = null
    },
  })
}

</script>
