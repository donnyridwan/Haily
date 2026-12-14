<!-- Four counters as one compact row of tiles (phone: 2x2). The dot colour always comes with a label. -->
<template>
	<div class="grid grid-cols-2 gap-2 md:grid-cols-4 md:gap-3">
		<div v-for="s in stats" :key="s.label" class="flex min-w-0 flex-col gap-1 rounded-lg border border-outline-gray-2 px-3 py-2.5 md:px-4 md:py-3">
			<div class="flex items-center gap-1.5">
				<span class="size-2 flex-none rounded-sm" :class="DOT[s.tone]" aria-hidden="true" />
				<span class="min-w-0 flex-1 truncate text-sm text-ink-gray-6">{{ s.label }}</span>
				<Icon :name="s.icon" :size="14" class="flex-none text-ink-gray-5 max-md:hidden" />
			</div>
			<div class="text-2xl font-semibold text-ink-gray-8">
				{{ s.value }}<span v-if="s.total" class="text-sm font-normal text-ink-gray-5">{{ ` / ${s.total}` }}</span>
			</div>
			<div class="truncate text-sm text-ink-gray-5 max-md:hidden">{{ s.caption }}</div>
		</div>
	</div>
</template>

<script setup lang="ts">
import { Icon } from '#lib/components/index.js';
import type { Stat } from './types.js';

defineProps<{ stats: Stat[] }>();
const DOT: Record<Stat['tone'], string> = { green: 'bg-surface-green-6', amber: 'bg-surface-amber-6', red: 'bg-surface-red-6', gray: 'bg-surface-gray-6' };
</script>
