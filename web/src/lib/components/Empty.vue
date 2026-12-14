<!-- Empty state: icon, title, text and an optional action (default slot). -->
<template>
	<div class="flex flex-col items-center gap-2 px-6 py-10 text-center">
		<span class="grid size-10 place-items-center rounded-full bg-surface-gray-2 text-ink-gray-6"><Icon :name="icon" :size="20" /></span>
		<p class="text-base-medium text-ink-gray-8">{{ title }}</p>
		<p v-if="text" class="max-w-sm text-p-sm text-ink-gray-6">{{ text }}</p>
		<slot />
	</div>
</template>

<script setup lang="ts">
import Icon from './Icon.vue';
import type { IconName } from './icons.js';

withDefaults(defineProps<{ icon?: IconName; title: string; text?: string }>(), { icon: 'inbox' });
</script>
