<!--
  Public sign-in style page (sign-in, connect, invite and reset links): a centred
  card on laptop, a full-screen column on phone.
-->
<template>
	<div class="flex min-h-dvh flex-col items-center bg-surface-base md:justify-center md:bg-surface-gray-1 md:px-4 md:py-10">
		<main class="flex w-full flex-1 flex-col gap-6 px-5 pb-6 pt-10 md:max-w-[400px] md:flex-none md:items-center md:rounded-7 md:border md:border-outline-gray-2 md:bg-surface-base md:px-8 md:pb-7 md:pt-9 md:shadow-sm">
			<img v-if="session.pub?.logo_url" class="size-11 rounded-6 object-cover" :src="session.pub.logo_url" alt="" />
			<span v-else class="grid size-11 place-items-center rounded-6 bg-surface-gray-10 text-base-semibold text-ink-base" aria-hidden="true">{{ initials(name || 'HAILY') }}</span>
			<div class="flex flex-col gap-1.5 md:text-center">
				<h1 class="text-2xl-semibold text-ink-gray-9">{{ title }}</h1>
				<p v-if="lead" class="text-p-base text-ink-gray-5">{{ lead }}</p>
			</div>
			<slot />
			<p v-if="$slots.footer" class="flex items-start gap-1.5 text-p-sm text-ink-gray-5 md:text-center"><slot name="footer" /></p>
		</main>
		<p class="flex items-start gap-1.5 px-5 pb-5 text-p-sm text-ink-gray-5 md:px-0 md:pb-0 md:pt-6 md:text-center">
			<Icon name="lock" :size="13" class="mt-0.5" />{{ t('auth.data_on_own_server', { name: name || t('app.name'), host }) }}
		</p>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import Icon from '#lib/components/Icon.vue';
import { t } from '#lib/i18n/index.js';
import { initials, session } from '#lib/session.js';

defineProps<{ title: string; lead?: string }>();
const name = computed(() => session.pub?.name ?? session.info?.business.name ?? '');
const host = location.host;
</script>
