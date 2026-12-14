<!-- 11.12 Employee asks to correct a past day's clock-in or clock-out. -->
<template>
	<PageHeader :title="t('requests.correction.title')" :back="`/me/attendance/${date}`" close :bell="false" />
	<Page size="narrow" class="min-h-full md:min-h-0">
		<p v-if="day === undefined" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<form v-else class="flex flex-1 flex-col gap-4" @submit.prevent="submit">
			<div class="flex flex-col gap-1.5">
				<span class="text-xs text-ink-gray-5">{{ t('requests.correction.which') }}</span>
				<TabButtons v-model="which" :options="whichOptions" fluid :aria-label="t('requests.correction.which')" />
			</div>
			<div class="grid grid-cols-2 gap-2.5">
				<TextInput :label="t('requests.form.date')" :model-value="formatDate(date, { weekday: true, year: false })" disabled>
					<template #prefix><Icon name="calendar" :size="14" /></template>
				</TextInput>
				<TextInput v-model="time" type="time" required :label="t(which === 'in' ? 'requests.correction.time_in' : 'requests.correction.time_out')" :error="errFor('time')" />
			</div>
			<Textarea v-model="reason" :label="t('common.reason')" :maxlength="1000" :rows="3" :error="errFor('reason')" />
			<AttachmentField v-model:file="file" :label="t('requests.correction.proof')" />
			<Alert :description="t('requests.correction.now', { text: recorded })" />
			<ErrorMessage v-if="generalError" :message="generalError" role="alert" />
			<span class="flex-1 md:hidden"></span>
			<Button type="submit" variant="solid" size="lg" class="w-full md:w-auto md:self-start" :loading="busy" :disabled="!time || !reason.trim()" :label="t('requests.form.submit')" />
		</form>
	</Page>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { Alert, Button, ErrorMessage, TabButtons, TextInput, Textarea } from 'frappe-ui';
import { ApiError, upload } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { tsMinutes } from '#lib/attendance/clock.js';
import type { MonthView } from '#lib/attendance/types.js';
import { Icon } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import AttachmentField from '#lib/requests/AttachmentField.vue';
import { correctionSummary } from '#lib/requests/logic.js';
import { Page } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const route = useRoute();
const router = useRouter();
const date = computed(() => String(route.params.date ?? ''));
const which = ref<'in' | 'out'>('out');
const time = ref('');
const reason = ref('');
const file = ref<File | null>(null);
const error = ref<ApiError | null>(null);
const busy = ref(false);

const { data: month, error: loadError } = useGet<MonthView>(() => `/me/attendance?month=${date.value.slice(0, 7)}`);
/** undefined while loading; null when the month failed or the day is missing (the form still shows). */
const day = computed(() => (month.value ? (month.value.days.find((x) => x.date === date.value) ?? null) : loadError.value ? null : undefined));
// Forgot to clock out is the common case; with no clock-in, start there.
watch(day, (d) => d !== undefined && (which.value = d?.record?.in_at ? 'out' : 'in'));

const whichOptions = computed(() => [
	{ value: 'out', label: t('requests.correction.which_out') },
	{ value: 'in', label: t('requests.correction.which_in') }
]);
const recorded = computed(() => {
	const rec = day.value?.record;
	return correctionSummary({
		start_min: null,
		end_min: null,
		payload: {
			which: which.value,
			recorded: {
				in_min: rec?.in_at ? tsMinutes(rec.in_at, session.tz) : null,
				out_min: rec?.out_at ? tsMinutes(rec.out_at, session.tz) : null
			}
		}
	}).recorded;
});
const errFor = (f: string) => (error.value && error.value.field === f ? tError(error.value.code) : '');
const generalError = computed(() => (error.value && !['time', 'reason'].includes(error.value.field ?? '') ? tError(error.value.code) : ''));

async function submit() {
	busy.value = true;
	error.value = null;
	try {
		const r = await upload<{ id: number }>('/me/requests', { kind: 'correction', work_date: date.value, which: which.value, time: time.value, reason: reason.value.trim(), file: file.value });
		router.replace(`/me/requests/new/sent?id=${r.id}`);
	} catch (err) {
		error.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}
</script>
