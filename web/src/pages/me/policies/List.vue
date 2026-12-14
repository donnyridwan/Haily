<!-- Employee · company policies; unconfirmed versions first. Back arrow on phone only (a sidebar item on laptop). -->
<template>
	<PageHeader :title="t('policies.my_title')" :back="viewport.phone ? '/me/profile' : undefined" :bell="false" />
	<Page size="narrow">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!rows.length" icon="file" :title="t('policies.my_empty')" />
		<ul v-else class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li v-for="p in rows" :key="p.id">
				<RouterLink :to="`/me/policies/${p.id}`" class="-mx-2 flex items-center gap-3 rounded px-2 py-3 hover:bg-surface-gray-2">
					<Icon name="file" class="text-ink-gray-5" />
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="truncate text-base text-ink-gray-8">{{ p.title }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ p.body }}</span>
					</span>
					<StatusBadge :tone="p.acked ? 'gray' : 'blue'" :label="t(p.acked ? 'policies.confirmed' : 'policies.new')" />
				</RouterLink>
			</li>
		</ul>
	</Page>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import { ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, StatusBadge } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import type { MyPolicy } from '#lib/policies/types.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const { data, error } = useGet<MyPolicy[]>('/policies?mine=1');
const rows = computed(() => [...(data.value ?? [])].sort((a, b) => Number(a.acked) - Number(b.acked)));
</script>
