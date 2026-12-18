<script setup>
import { onBeforeUnmount, onMounted, shallowRef } from 'vue'
import { Head } from '@inertiajs/vue3'

// Guests must stay outside the member shell and its verification redirect.
defineOptions({ layout: null })

const branches = [
  {
    name: 'Defence', motto: 'Protect our people', roles: 'Navy · Airforce · Marines',
    title: 'Stronger together.', logo: 'public-defence-logo.webp',
    description: 'Crew a warship, fly cover or support your team on the ground. Defence brings pilots and crews together to protect our people through coordinated action.',
  },
  {
    name: 'Industries', motto: 'Build our future', roles: 'Mining · Salvage · Hauling',
    title: 'Keep Horizon moving.', logo: 'public-industries-logo.webp',
    description: 'Work a mining laser, salvage a wreck or haul a full load to port. Industries crews turn resources into supplies for the next operation.',
  },
  {
    name: 'Frontiers', motto: 'Follow your curiosity', roles: 'Exploration · Scouting',
    title: 'See what lies ahead.', logo: 'public-frontiers-logo.webp',
    description: 'Scout a landing site, chart a route or head into unfamiliar space with a crew. Share what you find so others can follow.',
  },
  {
    name: 'Lifeline', motto: 'Bring them home', roles: 'Medical · Search and rescue',
    title: 'Answer the call.', logo: 'public-lifeline-logo.webp',
    description: 'Fly a rescue ship, reach a stranded pilot or care for an injured crewmate. Lifeline brings people back safely when a flight goes wrong.',
  },
]
const selected = shallowRef(branches[0])
const motionEnabled = shallowRef(false)
const branchDuration = 8000
let rotationTimer
let reducedMotion

function pauseRotation() {
  clearInterval(rotationTimer)
}

function restartRotation() {
  pauseRotation()
  if (!motionEnabled.value) return

  rotationTimer = setInterval(() => {
    const nextIndex = (branches.indexOf(selected.value) + 1) % branches.length
    selected.value = branches[nextIndex]
  }, branchDuration)
}

function selectBranch(branch) {
  selected.value = branch
  // Give a manually selected branch its full reading time.
  restartRotation()
}

function syncMotionPreference() {
  motionEnabled.value = !reducedMotion.matches
  restartRotation()
}

onMounted(() => {
  reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)')
  reducedMotion.addEventListener('change', syncMotionPreference)
  syncMotionPreference()
})

onBeforeUnmount(() => {
  pauseRotation()
  reducedMotion.removeEventListener('change', syncMotionPreference)
})

const socialLinks = {
  YouTube: 'https://www.youtube.com/@HorizonInterstellarSC',
  Instagram: 'https://www.instagram.com/horizon.interstellar/',
  TikTok: 'https://www.tiktok.com/@horizon.interstellar',
}

const steps = [
  ['Meet the community', 'Say hello on Discord.'],
  ['Find your footing', 'Join one of our beginner guides for an easy start.'],
  ['Fly with us', 'Join a Discord channel or sign up for an operation.'],
]

const eyebrow = 'text-[13px] font-semibold uppercase tracking-[1.3px] text-[#6d9bdd]'
const heading = 'text-[clamp(2.5rem,4vw,4.8125rem)] leading-[1.06] tracking-[-0.042em]'
const copy = 'space-y-6 text-[#b2c3d8] leading-[1.7] tracking-[0.08em]'
const rule = 'mb-8 h-1 w-full max-w-80 bg-linear-to-r from-[#4172f0] to-transparent'
const action = 'inline-flex items-center justify-center gap-5 px-7 font-bold text-white tracking-wide transition hover:brightness-125 [clip-path:polygon(12px_0,100%_0,100%_calc(100%-12px),calc(100%-12px)_100%,0_100%,0_12px)]'
const outline = 'inline-flex items-center justify-center gap-5 border border-[#729cca] px-6 font-bold text-white hover:bg-[#17365c]'
</script>

<template>
  <Head title="Horizon Interstellar" />
  <main id="top" class="bg-[#091b35] text-[#e7edf7]">
    <section class="relative isolate min-h-[clamp(42rem,56.25vw,67.5rem)] bg-[url('/images/public-valley.webp')] bg-cover bg-center">
      <video
        v-if="motionEnabled"
        src="/images/public-valley.webm"
        poster="/images/public-valley.webp"
        autoplay muted loop playsinline
        aria-hidden="true"
        class="pointer-events-none absolute inset-0 -z-10 size-full object-cover"
      ></video>
      <header class="bg-black/80 text-sm font-bold text-white">
        <div class="mx-auto flex max-w-[1920px] flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-6 lg:px-10 lg:py-1.5">
          <a href="#top" class="w-40 shrink-0 max-[360px]:w-32 sm:w-52 lg:w-64">
            <img src="/images/PNG_Horizontally_Logo.png" alt="Horizon Interstellar" width="1748" height="477" class="h-auto w-full">
          </a>
          <nav aria-label="Main navigation" class="order-last flex w-full justify-between gap-2 text-xs max-[360px]:text-[10px] lg:order-none lg:ml-auto lg:w-auto lg:gap-6 lg:text-sm xl:gap-8 [&_a]:text-white [&_a:hover]:text-sky-300">
            <a href="#about">About us</a>
            <a href="#branches">Our branches</a>
            <a href="#life">Life at Horizon</a>
            <a :href="route('portal.home')">Member Portal</a>
          </nav>
          <a href="#join" class="shrink-0 border border-[#6d9bdd] bg-[#182f58] px-4 py-3 text-white hover:bg-[#3465dc] lg:ml-5">Join Horizon</a>
        </div>
      </header>
      <div class="absolute inset-x-0 top-[23.5%] flex flex-col items-center text-center text-[#0e2e53] max-lg:top-[31%]">
        <p class="text-[clamp(10px,0.65vw,15px)] font-bold tracking-[0.32em] uppercase">A Star Citizen organization</p>
        <h1 class="my-[clamp(1.4rem,1.55vw,1.875rem)] w-[86%] max-w-[54rem] sm:w-[58%] lg:w-[45%]">
          <img src="/images/public-wordmark.webp" alt="Horizon Interstellar" class="w-full">
        </h1>
        <p class="text-[clamp(1.1rem,1.3vw,2rem)]">The future is on the Horizon.</p>
        <div class="mt-6 flex gap-3 text-xs font-bold tracking-wide sm:text-[15px]">
          <a href="#branches" class="bg-[#3465dc] px-4 py-4 text-white hover:bg-blue-700 sm:px-8">Find your place</a>
          <a href="#about" class="border border-[#81add8] bg-[#acd0f5]/85 px-4 py-4 text-[#0e2e53] hover:bg-sky-100 sm:px-8">Discover Horizon</a>
        </div>
      </div>
      <div class="absolute inset-x-0 bottom-0 flex h-20 items-center justify-between bg-linear-to-t from-[#091b35] to-transparent px-[5.4%] text-[10px] font-semibold tracking-wider text-[#b2c3d8] uppercase sm:text-xs">
        <span>UEE aligned · Lawful · Real life first</span>
        <a href="#about" class="hidden border-r border-blue-500 py-2 pr-4 text-[#b2c3d8] normal-case hover:text-white sm:block">Explore what's ahead</a>
        <span>Est. 2955</span>
      </div>
    </section>

    <section id="about" class="mx-auto grid max-w-[1920px] items-center gap-9 px-[5.4%] py-14 lg:grid-cols-[50.6%_1fr] lg:gap-[3.3vw] lg:pt-[3vw] lg:pb-[1.8vw]">
      <img src="/images/public-pilots.webp" alt="Two Horizon pilots standing side by side" class="aspect-[866/567] w-full object-cover [clip-path:polygon(28px_0,100%_0,100%_calc(100%-28px),calc(100%-28px)_100%,0_100%,0_28px)]">
      <div>
        <p :class="eyebrow">Your next chapter starts here</p>
        <h2 class="mt-4 mb-5 text-[clamp(2rem,2.8vw,3.3125rem)] leading-tight font-extrabold tracking-[-0.06em] uppercase">Welcome to Horizon</h2>
        <div :class="copy" class="max-w-[715px] text-[15px]">
          <p>Horizon Interstellar brings together people who want to make something of their time in Star Citizen. Explorers, industrial crews, combat pilots and medics all with different interests, all part of the same community.</p>
          <p>We're a lawful, UEE-loyal civilian organization with a simple idea: ambitious adventures work best with people you enjoy playing alongside. There's room to learn, take on a challenge, or just spend an evening in good company.</p>
          <p>New pilot or seasoned veteran, you don't have to find your way alone.</p>
        </div>
        <a href="#join" :class="action" class="mt-10 h-[68px] w-[252px] bg-[#2851b4] text-sm uppercase 2xl:mt-16">Join Horizon <span aria-hidden="true" class="text-2xl">→</span></a>
      </div>
    </section>

    <section class="relative flex min-h-[42.2vw] items-center border-y border-[#4974a6] px-[9.15%] py-16">
      <img loading="lazy" src="/images/public-formation.webp" alt="" class="absolute inset-0 size-full object-cover opacity-65">
      <div class="absolute inset-0 bg-[linear-gradient(#091b35cc,transparent_40%),linear-gradient(90deg,#091b35ef_15%,#091b35cc_54%,#091b354d)]"></div>
      <div class="relative max-w-[624px]">
        <div :class="rule"></div>
        <p :class="eyebrow">A community with a purpose</p>
        <h2 :class="heading" class="my-6">Find your crew.<br><span class="text-[#6d9bdd]">Go further</span></h2>
        <div :class="copy">
          <p>A good organization gives you people to call on and a reason to come back. At Horizon, shared operations, Squadrons and training bring players together around the thing they enjoy. Take a seat on a multicrew ship, find a wing to fly with.</p>
          <p>We take teamwork seriously and always treat real life as a priority. Operations are optional. You can get involved without making Star Citizen a second job.</p>
        </div>
        <a href="#branches" class="relative mt-12 inline-block pb-1 text-sm font-semibold tracking-widest text-[#6d9bdd] hover:text-white">
          Explore Our Branches
          <img src="/images/public-branch-underline.png" alt="" class="absolute bottom-0 left-0 h-[3px] w-full">
        </a>
      </div>
    </section>

    <section id="branches" class="bg-[linear-gradient(#091b354a,#091b354a),url('/images/public-stars.webp')] bg-cover bg-center px-[5%] pt-[max(4rem,6.25vw)] pb-[max(4rem,4.6vw)]">
      <div class="mx-auto max-w-[1245px]">
        <p :class="eyebrow">Four branches. One Horizon</p>
        <div class="mt-5 mb-12 flex flex-wrap items-end justify-between gap-6">
          <h2 :class="heading">Find your<br><span class="text-[#6d9bdd]">direction</span></h2>
          <p :class="copy" class="border-l-2 border-[#2851b4] pl-4 md:mr-[9%]">Different roles. Shared adventures.<br>Explore what you could be part of.</p>
        </div>
        <div class="grid border border-[#39516e] md:grid-cols-[28%_1fr]">
          <div class="grid grid-cols-2 bg-[#0a1b32] md:grid-cols-1">
            <button v-for="branch in branches" :key="branch.name" type="button" :aria-pressed="selected === branch"
              class="cursor-pointer border-r border-b border-[#39516e] p-4 text-left text-[#8faacd] motion-safe:transition-colors motion-safe:duration-300 hover:bg-[#102b4d] aria-pressed:border-b-blue-500 aria-pressed:bg-[#17365c] aria-pressed:text-white lg:px-7"
              @click="selectBranch(branch)">
              <span class="block text-lg tracking-tight lg:text-[26px]">{{ branch.name }}</span>
              <span class="text-[11px] font-semibold tracking-wider text-[#82afea]">{{ branch.motto }}</span>
            </button>
          </div>
          <!-- Stack panels in one grid cell so the tallest branch sets a stable height. -->
          <div class="grid" @focusin="pauseRotation" @focusout="restartRotation">
            <article v-for="branch in branches" :key="branch.name" :inert="selected !== branch" :aria-hidden="selected !== branch"
              class="relative col-start-1 row-start-1 flex min-h-[495px] items-end px-6 pb-7 motion-safe:transition-opacity motion-safe:duration-500 motion-safe:ease-in-out md:px-11"
              :class="selected === branch ? 'opacity-100' : 'opacity-0'">
              <img :src="`/images/public-${branch.name.toLowerCase()}.webp`" loading="lazy" alt="" class="absolute inset-0 size-full object-cover">
              <div class="absolute inset-0 bg-[linear-gradient(transparent,#030c198a_52%,#091b35db_76%,#091b35)] bg-black/43"></div>
              <img :src="`/images/${branch.logo}`" alt="" loading="lazy" class="absolute top-4 right-5 w-20 md:top-auto md:bottom-4 md:w-[15%]">
              <div class="relative max-w-[387px] md:mr-[18%]">
                <p :class="eyebrow" class="!text-[11px]">{{ branch.roles }}</p>
                <h3 class="my-3 text-[26px] font-medium tracking-tight">{{ branch.title }}</h3>
                <p :class="copy" class="text-sm md:text-[13px]">{{ branch.description }}</p>
                <a href="#join" class="mt-9 block text-xs font-semibold tracking-widest text-[#6d9bdd] hover:text-white">
                  Find your place in Horizon
                  <img src="/images/public-branch-underline.png" alt="" class="mt-2 h-[3px] w-[332px] max-w-full">
                </a>
              </div>
            </article>
          </div>
        </div>
      </div>
    </section>

    <div class="bg-[linear-gradient(#071d35de,#071d35de),url('/images/public-planet.webp')] bg-cover bg-bottom">
      <section id="life" class="relative flex min-h-[42.2vw] items-center justify-end border-y border-[#4974a6] px-[5.4%] py-16">
        <img loading="lazy" src="/images/public-city.webp" alt="" class="absolute inset-0 size-full object-cover opacity-40">
        <div class="absolute inset-0 bg-linear-to-b from-[#03172d] via-[#162a3f]/80 via-20% to-transparent"></div>
        <div class="relative max-w-[624px]">
          <div :class="rule"></div>
          <p :class="eyebrow">Make yourself at home</p>
          <h2 :class="heading" class="my-6">A shared purpose.<br><span class="text-[#6d9bdd]">Your own pace</span></h2>
          <div :class="copy">
            <p>You don't need to know everything before you join. Ask questions, learn with others and find the gameplay that makes you want to log in. For those who enjoy a little more structure, Squadrons and coordinated operations offer a familiar crew to grow with.</p>
            <p>Horizon is built around mutual respect, fair play and helping each other. Whether you have time for a long operation or a relaxed evening with friends, we want that time to be worth spending together.</p>
          </div>
        </div>
      </section>
      <section class="bg-linear-to-b from-[#003fff]/15 to-transparent px-[8%] py-8">
        <h2 class="mb-5 flex items-center gap-5 text-2xl font-semibold tracking-wider text-[#6d9bdd] uppercase md:ml-[5%]">Your first steps <span class="h-1 w-44 bg-linear-to-r from-blue-500 to-transparent"></span></h2>
        <ol class="grid gap-6 md:grid-cols-3 md:divide-x-2 md:divide-blue-600">
          <li v-for="([title, detail], index) in steps" :key="title" class="flex gap-4 text-xl font-semibold lg:text-[clamp(1.25rem,1.55vw,1.875rem)] md:pl-[3vw]">
            <span class="text-[#4172f0]">0{{ index + 1 }}</span>
            <div>{{ title }}<p class="mt-1 max-w-96 text-base leading-relaxed font-medium tracking-wide text-[#b2c3d8] xl:text-[22px]">{{ detail }}</p></div>
          </li>
        </ol>
      </section>
      <section id="join" class="px-5 pt-[max(5rem,9vw)] text-center">
        <p class="text-xl font-semibold tracking-wider text-[#6d9bdd] uppercase">There's a place for you here</p>
        <h2 class="my-5 text-[clamp(2rem,3vw,3.4375rem)] leading-tight font-extrabold uppercase">Ready to come aboard</h2>
        <p class="text-lg leading-relaxed tracking-wide text-[#b2c3d8] lg:text-[26px]">Visit our RSI page to learn more and apply.<br>Follow the Discord there to meet the community.</p>
        <div class="mx-auto mt-8 grid max-w-[810px] gap-5 text-lg sm:grid-cols-2 lg:gap-11 lg:text-2xl">
          <a href="https://robertsspaceindustries.com/en/orgs/SRN" :class="action" class="h-20 bg-[#2851b4] uppercase">Join Horizon <span aria-hidden="true">→</span></a>
          <a href="https://discord.gg/QCnubVuTMy" :class="outline" class="h-20"><img src="/images/public-discord.webp" alt="" class="w-11">Meet us on Discord</a>
        </div>
      </section>
      <footer class="relative pt-12">
        <div class="pb-8 text-center">
          <p class="mb-4 font-semibold tracking-wide text-[#b2c3d8]">Already a member? Open the member portal here.</p>
          <a :href="route('portal.home')" :class="outline" class="h-20 w-72 text-xl">Member Portal <span aria-hidden="true">→</span></a>
        </div>
        <div class="mb-8 ml-[3.6%] lg:absolute lg:top-6">
          <p class="mb-6 text-2xl font-extrabold text-white uppercase after:mt-3 after:block after:h-1 after:w-11 after:bg-blue-500">Connect</p>
          <div class="flex gap-5">
            <a v-for="(url, network) in socialLinks" :key="network" :href="url" target="_blank" rel="noopener noreferrer"
              class="grid size-20 place-items-center border border-blue-500 transition-colors hover:bg-[#17365c] focus-visible:outline-2 focus-visible:outline-sky-300">
              <img :src="`/images/public-${network.toLowerCase()}.webp`" :alt="network" loading="lazy" class="size-11 object-contain">
            </a>
          </div>
        </div>
        <p class="border-t border-[#4974a6] bg-[#061d46]/40 px-[3.6%] py-5 text-[clamp(0.8125rem,1vw,1.125rem)] leading-snug text-balance text-[#8799b8]">
          All game content and materials are copyright of Cloud Imperium Rights LLC and Cloud Imperium Rights Ltd. Star Citizen®, Squadron 42®, Roberts Space Industries®, and Cloud Imperium® are registered trademarks of Cloud Imperium Rights LLC. All rights reserved. Other content is available under Creative Commons Attribution-ShareAlike unless otherwise noted.
        </p>
      </footer>
    </div>
  </main>
</template>
