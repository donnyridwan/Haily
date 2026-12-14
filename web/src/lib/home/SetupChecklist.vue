<!-- "Selesaikan setup": the six setup steps with what is used until each is set. -->
<template>
	<Section :title="t('home.finish_setup')">
		<template #actions><span class="text-sm text-ink-gray-5">{{ t('home.setup_done_of', { n: done, total: steps.length }) }}</span></template>
		<Progress :value="(done * 100) / Math.max(1, steps.length)" size="sm" :aria-label="t('home.finish_setup')" />
		<ul class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li v-for="s in steps" :key="s.key" class="flex min-h-14 items-center gap-3 px-1 py-1.5">
				<Icon :name="s.done ? 'circleCheck' : 'circleDash'" :size="18" :class="s.done ? 'text-ink-green-6' : 'text-ink-gray-6'" />
				<span class="flex min-w-0 flex-1 flex-col">
					<span class="text-base" :class="s.done ? 'text-ink-gray-5' : 'font-medium text-ink-gray-8'">{{ s.title }}</span>
					<span class="text-sm text-ink-gray-5">{{ s.sub }}</span>
				</span>
				<span class="sr-only">{{ s.done ? t('home.step_done') : t('home.step_todo') }}</span>
				<Button v-if="!s.done && s.href" variant="outline" size="sm" :route="s.href" :label="t('home.set_up_now')" />
			</li>
		</ul>
	</Section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Button, Progress } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { Section } from '#lib/layout/index.js';
import type { Step } from './types.js';

const props = defineProps<{ steps: Step[] }>();
const done = computed(() => props.steps.filter((s) => s.done).length);
</script>
