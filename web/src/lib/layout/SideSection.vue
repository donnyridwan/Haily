<!-- A collapsible section of a side panel (or of a page): title row with chevron, then content. -->
<template>
	<section class="border-b border-outline-gray-1 last:border-b-0">
		<button type="button" class="flex w-full items-center gap-1.5 px-5 py-3 text-left" :aria-expanded="open" @click="open = !open">
			<Icon name="chevronRight" :size="14" :class="['text-ink-gray-5 transition-transform', open && 'rotate-90']" />
			<span class="flex-1 text-base-medium text-ink-gray-8">{{ title }}</span>
			<span v-if="$slots.actions" class="flex items-center gap-1" @click.stop><slot name="actions" /></span>
		</button>
		<div v-show="open" class="px-5 pb-4"><slot /></div>
	</section>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import Icon from '#lib/components/Icon.vue';

const props = withDefaults(defineProps<{ title: string; collapsed?: boolean }>(), { collapsed: false });
const open = ref(!props.collapsed);
</script>
