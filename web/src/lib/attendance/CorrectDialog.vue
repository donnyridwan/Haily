<!-- 04.3 Correct a day's clock-in/out times. A reason is required; it goes to the activity log. -->
<template>
	<Modal v-model:open="open" size="lg" :title="target ? t('attendance.correct.title', { name: target.name }) : ''" :description="description">
		<form v-if="target" id="correct-form" class="flex flex-col gap-4" @submit.prevent="save">
			<div class="grid grid-cols-2 gap-4 rounded-lg border border-outline-gray-1 bg-surface-gray-1 px-3 py-2.5">
				<div class="flex flex-col gap-0.5">
					<span class="text-sm text-ink-gray-5">{{ t('attendance.correct.recorded_in') }}</span>
					<span class="text-base-medium text-ink-gray-8">{{ target.record?.in_at ? formatClock(target.record.in_at, tz) : t('attendance.correct.none') }}</span>
				</div>
				<div class="flex flex-col gap-0.5">
					<span class="text-sm text-ink-gray-5">{{ t('attendance.correct.recorded_out') }}</span>
					<span class="text-base-medium text-ink-gray-8">{{ target.record?.out_at ? formatClock(target.record.out_at, tz) : t('attendance.correct.none') }}</span>
				</div>
			</div>
			<div class="grid grid-cols-2 gap-4">
				<TextInput v-model="inTime" type="time" :label="t('attendance.correct.in')" :error="fieldError('in_time')" />
				<TextInput v-model="outTime" type="time" :label="t('attendance.correct.out')" :error="fieldError('out_time')" />
			</div>
			<Textarea
				v-model="reason"
				:label="t('attendance.correct.reason')"
				:description="t('attendance.correct.reason_help')"
				:error="reasonMissing ? t('attendance.correct.reason_required') : fieldError('reason')"
				maxlength="300"
				aria-required="true"
			/>
			<ErrorMessage v-if="error && !FIELDS.includes(error.field ?? '')" :message="tError(error.code)" />
		</form>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="open = false" />
				<Button variant="solid" type="submit" form="correct-form" :loading="busy" :label="t('attendance.correct.save')">
					<template #prefix><Icon name="check" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script lang="ts">
import type { AttendanceRecord, Plan } from './types.js';
export type CorrectTarget = { employee_id: number; name: string; date: string; plan: Plan; record: AttendanceRecord | null };
</script>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, Textarea, TextInput } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { formatClock, formatDate, toTimeInput } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { tsMinutes } from './clock.js';
import { planLabel } from './week.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ target: CorrectTarget | null; tz: string }>();
const emit = defineEmits<{ saved: [] }>();

const FIELDS = ['in_time', 'out_time', 'reason'];
const inTime = ref('');
const outTime = ref('');
const reason = ref('');
const error = ref<ApiError | null>(null);
const reasonMissing = ref(false);
const busy = ref(false);

watch(open, (o) => {
	const target = props.target;
	if (!o || !target) return;
	const r = target.record;
	inTime.value = r?.in_at ? toTimeInput(tsMinutes(r.in_at, props.tz)) : toTimeInput(target.plan.schedule?.start_min);
	outTime.value = r?.out_at ? toTimeInput(tsMinutes(r.out_at, props.tz)) : '';
	reason.value = '';
	error.value = null;
	reasonMissing.value = false;
});

const description = computed(() =>
	props.target ? t('attendance.correct.sub', { date: formatDate(props.target.date, { weekday: 'long' }), shift: planLabel(props.target.plan, true) }) : undefined
);
const fieldError = (field: string) => (error.value?.field === field ? tError(error.value.code) : undefined);

async function save() {
	const target = props.target;
	if (!target) return;
	reasonMissing.value = !reason.value.trim();
	if (reasonMissing.value) return;
	busy.value = true;
	error.value = null;
	try {
		await post('/attendance/correct', { employee_id: target.employee_id, work_date: target.date, in_time: inTime.value || null, out_time: outTime.value || null, reason: reason.value });
		toast.show(t('attendance.correct.saved'), 'ok');
		open.value = false;
		emit('saved');
	} catch (err) {
		error.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}
</script>
