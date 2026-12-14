<!-- Employee · my warning letters. -->
<template>
	<PageHeader :title="t('profile.warnings')" back="/me/profile" :bell="false" />
	<Page size="narrow">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.length" icon="flag" :title="t('profile.warnings_empty')" :text="t('profile.warnings_empty_text')" />
		<ul v-else class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li v-for="w in data" :key="w.id"><WarningCard :w="w" phone /></li>
		</ul>
		<p class="flex gap-2 rounded-lg border border-outline-gray-1 bg-surface-gray-1 p-3 text-p-sm text-ink-gray-7">
			<Icon name="info" :size="15" class="mt-0.5 flex-none text-ink-gray-5" /><span>{{ t('profile.warnings_note') }}</span>
		</p>
	</Page>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon } from '#lib/components/index.js';
import type { WarningRow } from '#lib/employees/types.js';
import WarningCard from '#lib/employees/WarningCard.vue';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const id = computed(() => session.user?.employee_id ?? null);
const { data, error } = useGet<WarningRow[]>(() => (id.value ? `/employees/${id.value}/warnings` : null));
</script>
