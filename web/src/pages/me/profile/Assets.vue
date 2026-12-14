<!-- Employee · assets I hold (records kept by the admin). -->
<template>
	<PageHeader :title="t('profile.assets')" back="/me/profile" :bell="false" />
	<div class="flex flex-col gap-3 p-4">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.length" icon="layers" :title="t('profile.assets_empty')" />
		<ul v-else class="divide-y divide-outline-gray-1 overflow-hidden rounded-lg border border-outline-gray-2">
			<li v-for="a in data" :key="a.id" class="flex items-center gap-3 px-3.5 py-3">
				<Icon name="layers" class="text-ink-gray-5" />
				<span class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="truncate text-base text-ink-gray-8">{{ a.name }}</span>
					<span class="truncate text-sm text-ink-gray-5">{{ [a.note, `${t('employees.assets.col_handed')} ${formatDate(a.handed_on)}`].filter(Boolean).join(' · ') }}</span>
				</span>
				<StatusBadge v-if="a.returned_on" tone="gray" :label="t('employees.assets.returned_on', { date: formatDate(a.returned_on) })" />
				<StatusBadge v-else tone="green" :label="t('employees.assets.held')" />
			</li>
		</ul>
	</div>
</template>

<script setup lang="ts">
import { ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, StatusBadge } from '#lib/components/index.js';
import type { Asset } from '#lib/employees/types.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const { data, error } = useGet<Asset[]>('/me/assets');
</script>
