<!-- Employee · company policies; unconfirmed versions first. -->
<template>
	<PageHeader :title="t('policies.my_title')" back="/me/profile" :bell="false" />
	<div class="flex flex-col gap-3 p-4">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!rows.length" icon="file" :title="t('policies.my_empty')" />
		<ul v-else class="divide-y divide-outline-gray-1 overflow-hidden rounded-lg border border-outline-gray-2">
			<li v-for="p in rows" :key="p.id">
				<RouterLink :to="`/me/policies/${p.id}`" class="flex items-center gap-3 px-3 py-3 hover:bg-surface-gray-2">
					<Icon name="file" class="text-ink-gray-5" />
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="truncate text-base text-ink-gray-8">{{ p.title }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ p.body }}</span>
					</span>
					<StatusBadge :tone="p.acked ? 'gray' : 'blue'" :label="t(p.acked ? 'policies.confirmed' : 'policies.new')" />
				</RouterLink>
			</li>
		</ul>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink } from 'vue-router';
import { ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, StatusBadge } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import type { MyPolicy } from '#lib/policies/types.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const { data, error } = useGet<MyPolicy[]>('/policies?mine=1');
const rows = computed(() => [...(data.value ?? [])].sort((a, b) => Number(a.acked) - Number(b.acked)));
</script>
