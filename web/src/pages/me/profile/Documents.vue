<!-- Employee · my documents. Tapping a row downloads the file. -->
<template>
	<PageHeader :title="t('profile.my_documents')" back="/me/profile" :bell="false" />
	<Page size="narrow">
		<Alert v-if="contract && (contract.soon || contract.ended)" theme="amber" :description="t(contract.ended ? 'profile.docs_contract_ended' : 'profile.docs_contract_notice', { date: formatDate(contractEnd) })" />
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.length" icon="folder" :title="t('profile.docs_empty')" :text="t('profile.docs_empty_text')" />
		<ul v-else class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li v-for="d in data" :key="d.id">
				<a class="-mx-2 flex min-h-[60px] items-center gap-3 rounded px-2 py-2 hover:bg-surface-gray-2" :href="`/api/v1/documents/${d.id}/file`" download>
					<span :class="['grid size-8 flex-none place-items-center rounded bg-surface-gray-2', d.mime.startsWith('image/') ? 'text-ink-gray-5' : 'text-ink-red-6']">
						<Icon :name="d.mime.startsWith('image/') ? 'image' : 'file'" />
					</span>
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="truncate text-base text-ink-gray-8">{{ d.title || d.file_name }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ meta(d) }}</span>
					</span>
					<Icon name="download" class="text-ink-gray-5" :label="t('common.download')" />
				</a>
			</li>
		</ul>
	</Page>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Alert, ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon } from '#lib/components/index.js';
import { docTypeLabel, today, tsDate } from '#lib/employees/labels.js';
import { contractState, latestContractEnd } from '#lib/employees/logic.js';
import type { DocumentRow } from '#lib/employees/types.js';
import { formatDate, formatRange } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const id = computed(() => session.user?.employee_id ?? null);
const { data, error } = useGet<DocumentRow[]>(() => (id.value ? `/employees/${id.value}/documents` : null));
const contractEnd = computed(() => (data.value ? latestContractEnd(data.value) : null));
const contract = computed(() => contractState(contractEnd.value, today()));

function meta(d: DocumentRow): string {
	const type = docTypeLabel(d.doc_type);
	if (d.contract_start && d.contract_end) return t('profile.docs_meta_range', { type, range: formatRange(d.contract_start, d.contract_end) });
	return t('profile.docs_meta_uploaded', { type, date: formatDate(tsDate(d.created_at)) });
}
</script>
