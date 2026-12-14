<!-- "Perlu tindakan": things the admin should look at. Rows with nothing to do are left out by the caller. -->
<template>
	<Section :title="t('home.action_needed')">
		<template v-if="laptopCount" #actions><Badge class="max-md:hidden" theme="gray" :label="String(laptopCount)" /></template>
		<p v-if="!actions.length" class="flex items-center gap-2 border-y border-outline-gray-1 py-3 text-base text-ink-gray-5">
			<Icon name="circleCheck" class="text-ink-green-6" />{{ t('home.all_clear') }}
		</p>
		<ul v-else class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li v-for="a in actions" :key="a.key" :class="{ 'md:hidden': a.phoneOnly }">
				<RouterLink :to="a.href" class="flex min-h-14 items-center gap-3 px-1 hover:bg-surface-gray-1">
					<span class="grid size-8 flex-none place-items-center rounded bg-surface-gray-2 text-ink-gray-6"><Icon :name="a.icon" :size="15" /></span>
					<span class="flex min-w-0 flex-1 flex-col">
						<span class="truncate text-base text-ink-gray-8">{{ a.title }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ a.sub }}</span>
					</span>
					<Badge theme="gray" :label="a.count" />
					<Icon name="chevronRight" class="flex-none text-ink-gray-4" />
				</RouterLink>
			</li>
		</ul>
	</Section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import { Badge } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { Section } from '#lib/layout/index.js';
import type { Action } from './types.js';

const props = defineProps<{ actions: Action[] }>();
const laptopCount = computed(() => props.actions.filter((a) => !a.phoneOnly).length);
</script>
