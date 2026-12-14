<!-- "Perlu tindakan": things the admin should look at. Rows with nothing to do are left out by the caller. -->
<template>
	<section class="flex flex-col md:overflow-hidden md:rounded-lg md:border md:border-outline-gray-2 md:bg-surface-base">
		<header class="flex h-12 items-center gap-2 border-b border-outline-gray-1 px-4 max-md:hidden">
			<Icon name="inbox" class="text-ink-gray-6" />
			<h2 class="text-base-medium text-ink-gray-8">{{ t('home.action_needed') }}</h2>
			<Badge v-if="laptopCount" theme="gray" :label="String(laptopCount)" />
		</header>
		<h2 class="mb-3 pt-1 text-lg-semibold text-ink-gray-8 md:hidden">{{ t('home.action_needed') }}</h2>
		<p v-if="!actions.length" class="flex items-center gap-2 p-4 text-base text-ink-gray-5 max-md:rounded-lg max-md:border max-md:border-outline-gray-2">
			<Icon name="circleCheck" class="text-ink-green-6" />{{ t('home.all_clear') }}
		</p>
		<ul v-else class="divide-y divide-outline-gray-1 max-md:overflow-hidden max-md:rounded-lg max-md:border max-md:border-outline-gray-2 max-md:bg-surface-base">
			<li v-for="a in actions" :key="a.key" :class="{ 'md:hidden': a.phoneOnly }">
				<RouterLink :to="a.href" class="flex min-h-14 items-center gap-3 px-3 hover:bg-surface-gray-1 md:px-4">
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
	</section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import { Badge } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import type { Action } from './types.js';

const props = defineProps<{ actions: Action[] }>();
const laptopCount = computed(() => props.actions.filter((a) => !a.phoneOnly).length);
</script>
