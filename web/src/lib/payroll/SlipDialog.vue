<!-- Payslip preview for Admin, with the PDF in the current language. -->
<template>
	<Modal v-model:open="open" :title="t('payroll.slip_title', { name })" :description="sub || undefined">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!slip" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<SlipView v-else :slip="slip" />
		<template #actions>
			<div class="flex justify-end">
				<DownloadLink v-if="slip && employeeId !== null" variant="solid" :href="`/api/v1/payroll/periods/${periodId}/slips/${employeeId}/pdf?lang=${i18n.locale}`">
					{{ t('payroll.download_pdf') }}
				</DownloadLink>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { ErrorMessage } from 'frappe-ui';
import { useGet } from '#lib/api/useGet.js';
import { Modal } from '#lib/components/index.js';
import { formatDate, formatMonth, isoDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import DownloadLink from './DownloadLink.vue';
import SlipView from './SlipView.vue';
import type { Slip } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ periodId: number; employeeId: number | null; name: string }>();

const path = computed(() => (open.value && props.employeeId !== null ? `/payroll/periods/${props.periodId}/slips/${props.employeeId}` : null));
const { data, error } = useGet<Slip>(path);
// Hide the previous employee's slip while the next one loads.
const slip = computed(() => (data.value && data.value.item.employee_id === props.employeeId ? data.value : null));

const sub = computed(() => {
	if (!slip.value) return '';
	const period = formatMonth(slip.value.period.year, slip.value.period.month);
	const at = slip.value.period.published_at;
	return at ? t('payroll.slip_sub', { period, date: formatDate(isoDate(new Date(at), session.tz)) }) : period;
});
</script>
