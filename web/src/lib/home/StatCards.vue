<!-- Four counters (laptop row of cards; phone 2x2 tiles). The dot colour always comes with a label. -->
<template>
	<div class="grid grid-cols-2 gap-2 md:gap-4 lg:grid-cols-4">
		<div v-for="s in stats" :key="s.label" class="flex min-w-0 flex-col gap-1.5 rounded-lg border border-outline-gray-2 bg-surface-base px-3 py-2.5 md:gap-3 md:p-4">
			<div class="flex items-center gap-1.5">
				<span class="size-2 flex-none rounded-sm md:hidden" :class="DOT[s.tone]" aria-hidden="true" />
				<span class="min-w-0 flex-1 truncate text-sm text-ink-gray-5 md:text-base md:text-ink-gray-7">{{ s.label }}</span>
				<Icon :name="s.icon" class="flex-none text-ink-gray-5 max-md:hidden" />
			</div>
			<div class="text-3xl font-semibold text-ink-gray-8 md:text-6xl">
				{{ s.value }}<span v-if="s.total" class="max-md:text-xs max-md:font-normal max-md:text-ink-gray-5">{{ ` / ${s.total}` }}</span>
			</div>
			<div class="flex min-w-0 items-center gap-1.5 text-sm text-ink-gray-5 max-md:hidden">
				<span class="size-2 flex-none rounded-sm" :class="DOT[s.tone]" aria-hidden="true" />
				<span class="truncate">{{ s.caption }}</span>
			</div>
		</div>
	</div>
</template>

<script setup lang="ts">
import { Icon } from '#lib/components/index.js';
import type { Stat } from './types.js';

defineProps<{ stats: Stat[] }>();
const DOT: Record<Stat['tone'], string> = { green: 'bg-surface-green-6', amber: 'bg-surface-amber-6', red: 'bg-surface-red-6', gray: 'bg-surface-gray-6' };
</script>
