<template>
  <Head title="Welcome" />

  <HorizonContainer class="!px-3 !py-5 sm:!px-6 md:!py-8 xl:!px-10">
    <div class="mx-auto w-full max-w-7xl space-y-4">
      <section aria-labelledby="welcome-title" class="hz-surface-welcome relative isolate overflow-hidden rounded-md border border-white/[0.1] px-4 sm:px-8">
        <div aria-hidden="true" class="pointer-events-none absolute inset-0 -z-10">
          <div class="absolute inset-0 bg-radial-[ellipse_at_50%_45%] from-sky-500/14 via-[color:var(--horizon-sunset-blue)]/10 to-transparent"></div>
          <div class="absolute inset-x-0 top-0 h-px bg-linear-to-r from-transparent via-sky-300/50 to-transparent"></div>
          <div class="absolute left-1/2 top-1/2 aspect-square w-[72%] max-w-[36rem] -translate-x-1/2 -translate-y-1/2 rounded-full border border-sky-200/[0.07]"></div>
          <div class="absolute left-1/2 top-1/2 aspect-square w-[88%] max-w-[45rem] -translate-x-1/2 -translate-y-1/2 rounded-full border border-sky-200/[0.05]"></div>
        </div>

        <div class="flex items-center gap-3 pt-4 sm:pt-6">
          <span class="font-mono text-[0.65rem] font-semibold uppercase tracking-[0.24em] text-sky-200/90">Horizon Command Deck</span>
          <span aria-hidden="true" class="h-px flex-1 bg-linear-to-r from-sky-200/25 to-white/[0.06]"></span>
        </div>

        <div class="relative mx-auto flex max-w-3xl flex-col items-center pb-7 pt-7 text-center sm:pb-9 sm:pt-8">
          <h1 id="welcome-title" class="w-full max-w-[42rem] motion-safe:animate-[hz-fade-in_var(--motion-normal)_var(--ease-smooth)]">
            <img
              src="/images/PNG_Primaryly_Logo.png"
              alt="Horizon Interstellar"
              width="1521"
              height="990"
              fetchpriority="high"
              class="mx-auto h-auto w-full drop-shadow-[0_12px_36px_rgba(14,165,233,0.18)]"
            />
          </h1>
          <p class="mt-1 text-sm font-semibold tracking-wide text-text-secondary sm:text-base">Welcome back.</p>
        </div>
      </section>

      <nav aria-label="Command deck shortcuts">
        <ul class="grid gap-2.5 sm:grid-cols-3">
          <li v-for="shortcut in shortcuts" :key="shortcut.href">
            <Link
              :href="shortcut.href"
              class="hz-surface-welcome group grid h-full grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 rounded-md border border-white/[0.08] px-3 py-3.5 transition-colors hover:border-sky-200/35 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-300 lg:px-4"
            >
              <span aria-hidden="true" class="font-mono text-xs tabular-nums text-sky-200/80">{{ shortcut.number }}</span>
              <span class="min-w-0 border-l border-white/10 pl-3">
                <span class="block font-bold text-horizon-white">{{ shortcut.label }}</span>
                <span class="mt-0.5 block text-xs leading-5 text-text-secondary">{{ shortcut.description }}</span>
              </span>
              <span aria-hidden="true" class="text-text-secondary group-hover:text-sky-200">&rarr;</span>
            </Link>
          </li>
        </ul>
      </nav>
    </div>
  </HorizonContainer>
</template>

<script setup>
import { Head, Link } from '@inertiajs/vue3'
import HorizonContainer from '@/Components/HorizonContainer.vue'

const shortcuts = [
  { number: '01', label: 'Operations', description: 'Find your next mission.', href: '/portal/operations' },
  { number: '02', label: 'Squadron Directory', description: 'Explore Horizon squadrons.', href: '/portal/squadrons' },
  { number: '03', label: 'Archive', description: 'Read doctrine and records.', href: '/portal/archive' },
]
</script>
