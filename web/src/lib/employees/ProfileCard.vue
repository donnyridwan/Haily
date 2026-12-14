<!-- Profile card: header with icon + title (+ count, + #right), then the body. -->
<template>
	<section class="flex flex-col rounded-lg border border-outline-gray-2 bg-surface-base">
		<header class="flex min-h-12 items-center gap-2 border-b border-outline-gray-1 px-4 py-2">
			<Icon :name="icon" class="text-ink-gray-5" />
			<h2 class="text-base-medium text-ink-gray-8">{{ title }}</h2>
			<span v-if="count !== undefined" class="text-sm text-ink-gray-5">{{ count }}</span>
			<span class="flex-1"></span>
			<slot name="right" />
		</header>
		<div :class="flush ? '' : 'flex flex-col gap-2 p-4'"><slot /></div>
	</section>
</template>

<script setup lang="ts">
import Icon from '#lib/components/Icon.vue';
import type { IconName } from '#lib/components/icons.js';

withDefaults(defineProps<{ icon: IconName; title: string; count?: number; flush?: boolean }>(), { flush: false });
</script>
