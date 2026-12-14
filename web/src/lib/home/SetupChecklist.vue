<!-- "Selesaikan setup": the six setup steps with what is used until each is set. -->
<template>
	<section class="overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-base">
		<header class="flex h-12 items-center gap-2 border-b border-outline-gray-1 px-4">
			<Icon name="settings" class="text-ink-gray-6" />
			<h2 class="flex-1 text-base-medium text-ink-gray-8">{{ t('home.finish_setup') }}</h2>
			<span class="text-sm text-ink-gray-5">{{ t('home.setup_done_of', { n: done, total: steps.length }) }}</span>
		</header>
		<div class="px-4 pb-1.5 pt-3.5">
			<Progress :value="(done * 100) / Math.max(1, steps.length)" size="sm" :aria-label="t('home.finish_setup')" />
		</div>
		<ul class="divide-y divide-outline-gray-1">
			<li v-for="s in steps" :key="s.key" class="flex min-h-14 items-center gap-3 px-4 py-1.5">
				<Icon :name="s.done ? 'circleCheck' : 'circleDash'" :size="18" :class="s.done ? 'text-ink-green-6' : 'text-ink-gray-6'" />
				<span class="flex min-w-0 flex-1 flex-col">
					<span class="text-base" :class="s.done ? 'text-ink-gray-5' : 'font-medium text-ink-gray-8'">{{ s.title }}</span>
					<span class="text-sm text-ink-gray-5">{{ s.sub }}</span>
				</span>
				<span class="sr-only">{{ s.done ? t('home.step_done') : t('home.step_todo') }}</span>
				<Button v-if="!s.done && s.href" variant="outline" size="sm" :route="s.href" :label="t('home.set_up_now')" />
			</li>
		</ul>
	</section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Button, Progress } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import type { Step } from './types.js';

const props = defineProps<{ steps: Step[] }>();
const done = computed(() => props.steps.filter((s) => s.done).length);
</script>
