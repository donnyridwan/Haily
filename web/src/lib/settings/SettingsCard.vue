<!-- Settings card: optional head (icon, title, #actions), body in the default slot, optional #foot. -->
<template>
	<section class="max-w-3xl rounded-lg border border-outline-gray-2 bg-surface-base">
		<div v-if="title" class="flex min-h-12 flex-wrap items-center gap-2 border-b border-outline-gray-1 px-4 py-2 text-ink-gray-7">
			<Icon v-if="icon" :name="icon" />
			<slot name="title"><h2 class="flex-1 text-base-semibold text-ink-gray-8">{{ title }}</h2></slot>
			<slot name="actions" />
		</div>
		<slot />
		<div v-if="$slots.foot" class="rounded-b-lg bg-surface-gray-1 px-4 py-3"><slot name="foot" /></div>
	</section>
</template>

<script setup lang="ts">
import Icon from '#lib/components/Icon.vue';
import type { IconName } from '#lib/components/icons.js';

defineProps<{ title?: string; icon?: IconName }>();
</script>
