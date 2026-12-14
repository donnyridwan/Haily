<!-- Round avatar: photo when there is one, otherwise two initials on a tint picked from the name. -->
<template>
	<span :class="['inline-grid shrink-0 place-items-center overflow-hidden rounded-full font-medium leading-none', SIZES[size], src ? 'bg-surface-gray-2' : TINTS[tint]]" :aria-label="name" role="img">
		<img v-if="src" :src="src" alt="" class="h-full w-full object-cover" />
		<span v-else aria-hidden="true">{{ initials(name) }}</span>
	</span>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { initials } from '#lib/session.js';

type Size = 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl';
const props = withDefaults(defineProps<{ name: string; src?: string | null; size?: Size }>(), { size: 'md' });
// Sizes as frappe-ui's Avatar; the initials scale with them.
const SIZES: Record<Size, string> = {
	xs: 'size-4 text-[8px]',
	sm: 'size-5 text-[9px]',
	md: 'size-6 text-[10px]',
	lg: 'size-7 text-[11px]',
	xl: 'size-8 text-xs',
	'2xl': 'size-10 text-sm',
	'3xl': 'size-12 text-base'
};
const TINTS = ['bg-surface-blue-2 text-ink-blue-7', 'bg-surface-green-2 text-ink-green-7', 'bg-surface-violet-2 text-ink-violet-7', 'bg-surface-amber-2 text-ink-amber-7', 'bg-surface-red-2 text-ink-red-7'];
const tint = computed(() => [...props.name].reduce((a, c) => a + c.charCodeAt(0), 0) % TINTS.length);
</script>
