<!--
  Fields of a request form for one kind (09.17–09.20, also used in the admin dialog 05.5).
  Asks the server for a preview (work days, balance, over-quota) as the dates change.
-->
<template>
	<template v-if="draft.kind === 'leave' || draft.kind === 'permit'">
		<!-- Employee form (09.18) picks Sakit/Izin with segments; the admin dialog (05.5) uses a select. -->
		<div v-if="draft.kind === 'permit' && !forEmployee && types.length > 1 && types.length <= 3" class="flex flex-col gap-1.5">
			<span class="text-sm leading-tighter text-ink-gray-6">{{ t('requests.form.type') }}</span>
			<TabButtons v-model="leaveTypeId" fluid :options="types.map((lt) => ({ value: lt.id, label: leaveTypeLabel(lt.code, lt.name) }))" />
			<ErrorMessage :message="errFor('leave_type_id')" />
		</div>
		<Select
			v-else
			:id="`${uid}-type`"
			v-model="draft.leave_type_id"
			:label="draft.kind === 'leave' ? t('requests.form.leave_type') : t('requests.form.permit_type')"
			:options="types.map((lt) => ({ value: lt.id, label: leaveTypeLabel(lt.code, lt.name) }))"
			:empty-text="t('common.no_results')"
			:error="errFor('leave_type_id')"
		/>
		<div class="grid grid-cols-2 gap-2.5">
			<TextInput :id="`${uid}-start`" v-model="draft.start_date" type="date" :label="t('requests.form.start')" :aria-invalid="!!errFor('start_date') || undefined" />
			<TextInput :id="`${uid}-end`" v-model="draft.end_date" type="date" :min="draft.start_date" :label="t('requests.form.end')" :aria-invalid="!!errFor('end_date') || undefined" />
		</div>
		<ErrorMessage :message="errFor('start_date', 'end_date')" />
		<template v-if="preview">
			<div class="flex min-h-10 items-center justify-between gap-2 rounded bg-surface-gray-2 px-3 py-2.5" aria-live="polite">
				<span class="text-base-medium text-ink-gray-8">{{ t('requests.work_days', { n: preview.days }) }}</span>
				<span v-if="bal" class="text-sm text-ink-gray-6">{{ t('requests.form.left_after', { n: signed(bal.after) }) }}</span>
			</div>
			<Alert
				v-if="preview.over_quota && bal"
				theme="amber"
				role="status"
				:title="t('requests.list.over_quota')"
				:description="
					employeeName
						? t('requests.over_quota_admin', { name: employeeName, have: signed(bal.before), days: preview.days, after: signed(bal.after) })
						: t('requests.form.over_quota', { have: signed(bal.before), days: preview.days })
				"
			/>
		</template>
	</template>

	<template v-else-if="draft.kind === 'overtime'">
		<TextInput :id="`${uid}-date`" v-model="draft.start_date" type="date" :label="t('requests.form.date')" :error="errFor('start_date')" />
		<div class="grid grid-cols-2 gap-2.5">
			<TextInput :id="`${uid}-st`" v-model="draft.start_time" type="time" :label="t('requests.form.start')" :aria-invalid="!!errFor('start_time') || undefined" />
			<TextInput :id="`${uid}-et`" v-model="draft.end_time" type="time" :label="t('requests.form.end')" :aria-invalid="!!errFor('end_time') || undefined" />
		</div>
		<ErrorMessage :message="errFor('start_time', 'end_time')" />
		<div v-if="otMinutes" class="flex min-h-10 items-center justify-between gap-2 rounded bg-surface-gray-2 px-3 py-2.5" aria-live="polite">
			<span class="text-base-medium text-ink-gray-8">{{ t('requests.form.overtime_hours', { d: formatDuration(otMinutes.mins) }) }}</span>
			<span v-if="otMinutes.overnight" class="text-sm text-ink-gray-6">{{ t('requests.form.overnight') }}</span>
		</div>
	</template>

	<template v-else>
		<Select
			:id="`${uid}-cat`"
			v-model="draft.category_id"
			:label="t('requests.form.category')"
			:options="activeCategories.map((c) => ({ value: c.id, label: categoryLabel(c.code, c.name) }))"
			:empty-text="t('common.no_results')"
			:error="errFor('category_id')"
		/>
		<div class="grid grid-cols-2 gap-2.5">
			<TextInput :id="`${uid}-date`" v-model="draft.start_date" type="date" :label="t('requests.form.date')" :error="errFor('start_date')" />
			<div class="flex flex-col gap-1.5">
				<label :for="`${uid}-amount`" class="text-sm leading-tighter text-ink-gray-6">{{ t('requests.form.amount') }}</label>
				<MoneyInput :id="`${uid}-amount`" v-model="draft.amount" :invalid="!!errFor('amount')" />
				<ErrorMessage :message="errFor('amount')" />
			</div>
		</div>
	</template>

	<!-- Figma 05.5: leave and permit ask the reason before the attachment. -->
	<Textarea v-if="reasonFirst" :id="`${uid}-reason`" v-model="draft.reason" :label="reasonLabel" :rows="3" maxlength="1000" :error="errFor('reason')" />

	<template v-if="draft.kind === 'reimbursement'">
		<div class="flex flex-col gap-1.5">
			<span class="text-sm leading-tighter text-ink-gray-6">{{ t('requests.form.receipt') }}</span>
			<input ref="fileInput" class="sr-only" type="file" accept="image/*,application/pdf" :aria-label="t('requests.form.receipt')" tabindex="-1" @change="pick" />
			<div class="flex gap-2.5">
				<div v-if="draft.file" class="relative flex h-[120px] w-24 flex-col items-center justify-center gap-1.5 overflow-hidden rounded border border-outline-gray-2 bg-surface-gray-2 text-ink-gray-5">
					<img v-if="fileUrl" :src="fileUrl" :alt="draft.file.name" class="absolute inset-0 h-full w-full object-cover" />
					<template v-else>
						<Icon name="receipt" :size="24" />
						<span class="max-w-[88px] truncate text-xs">{{ draft.file.name }}</span>
					</template>
				</div>
				<button
					type="button"
					class="flex h-[120px] w-24 flex-col items-center justify-center gap-1.5 rounded border border-dashed border-outline-gray-3 text-xs text-ink-gray-5 hover:bg-surface-gray-1"
					@click="fileInput?.click()"
				>
					<Icon name="camera" :size="20" />
					<span>{{ draft.file ? t('requests.form.retake') : t('requests.form.add_receipt') }}</span>
				</button>
			</div>
			<ErrorMessage :message="errFor('file')" />
		</div>
	</template>
	<div v-else-if="draft.kind !== 'overtime'" class="flex flex-col gap-1.5">
		<AttachmentField v-model:file="draft.file" :label="type?.category === 'sick' ? t('requests.form.doctor_note') : t('common.attachment')" :optional="!type?.needs_attachment" />
		<ErrorMessage :message="errFor('file')" />
	</div>

	<Textarea v-if="!reasonFirst" :id="`${uid}-reason`" v-model="draft.reason" :label="reasonLabel" :rows="3" maxlength="1000" :error="errFor('reason')" />

	<Alert v-if="draft.kind === 'overtime'" :icon="false" :description="t('requests.form.overtime_note')" />
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, ref, useTemplateRef, watch, watchEffect } from 'vue';
import { Alert, ErrorMessage, Select, TabButtons, TextInput, Textarea } from 'frappe-ui';
import { upload, ApiError } from '#lib/api/client.js';
import { Icon, MoneyInput } from '#lib/components/index.js';
import { formatDuration, parseHM } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import AttachmentField from './AttachmentField.vue';
import { categoryLabel, draftFields, formBalance, leaveTypeLabel, overtimeMinutes, previewReady, signed } from './logic.js';
import type { Category, Draft, LeaveType, Preview } from './types.js';

const draft = defineModel<Draft>('draft', { required: true });
const preview = defineModel<Preview | null>('preview', { default: null });
const props = withDefaults(
	defineProps<{
		leaveTypes: LeaveType[];
		categories: Category[];
		/** Admin filing for someone: the preview uses this employee. */
		employeeId?: number | null;
		/** Admin form: no preview until an employee is chosen. */
		forEmployee?: boolean;
		/** Error from the last submit, shown next to its field. */
		error?: ApiError | null;
		uid?: string;
		/** For the over-quota warning in the admin dialog. */
		employeeName?: string;
	}>(),
	{ employeeId: null, forEmployee: false, error: null, uid: 'rq', employeeName: '' }
);

const types = computed(() =>
	props.leaveTypes.filter((lt) => lt.active && (draft.value.kind === 'leave' ? lt.category === 'leave' : lt.category !== 'leave'))
);
const activeCategories = computed(() => props.categories.filter((c) => c.active));
const type = computed(() => props.leaveTypes.find((lt) => lt.id === draft.value.leave_type_id));
// TabButtons values are string | number; the draft keeps a number.
const leaveTypeId = computed({
	get: () => draft.value.leave_type_id ?? undefined,
	set: (v) => (draft.value.leave_type_id = Number(v))
});

// Pick the first type/category when the kind changes or the current one does not fit.
watchEffect(() => {
	const d = draft.value;
	if ((d.kind === 'leave' || d.kind === 'permit') && types.value.length && !types.value.some((lt) => lt.id === d.leave_type_id)) {
		d.leave_type_id = types.value[0].id;
	}
	if (d.kind === 'reimbursement' && activeCategories.value.length && !activeCategories.value.some((c) => c.id === d.category_id)) {
		d.category_id = activeCategories.value[0].id;
	}
});
// Keep the end date on or after the start date.
watchEffect(() => {
	const d = draft.value;
	if (d.start_date && (!d.end_date || d.end_date < d.start_date)) d.end_date = d.start_date;
});

// ---- Preview ------------------------------------------------------------
const previewError = ref<ApiError | null>(null);
let seq = 0;
let timer: ReturnType<typeof setTimeout> | undefined;
watch(
	() => ({
		ready: previewReady(draft.value) && (!props.forEmployee || !!props.employeeId),
		fields: draftFields(draft.value, { employee_id: props.employeeId, withFile: !!type.value?.needs_attachment })
	}),
	({ ready, fields }) => {
		clearTimeout(timer);
		if (!ready) {
			preview.value = null;
			previewError.value = null;
			return;
		}
		const n = ++seq;
		timer = setTimeout(async () => {
			try {
				const p = await upload<Preview>('/requests/preview', fields);
				if (n === seq) {
					preview.value = p;
					previewError.value = null;
				}
			} catch (e) {
				if (n !== seq) return;
				preview.value = null;
				previewError.value = e instanceof ApiError && e.field !== 'file' ? e : null;
			}
		}, 250);
	},
	{ immediate: true }
);
onBeforeUnmount(() => clearTimeout(timer));

const shownError = computed(() => props.error ?? previewError.value);
const errFor = (...fields: string[]) => (shownError.value?.field && fields.includes(shownError.value.field) ? tError(shownError.value.code) : '');

const deducts = computed(() => draft.value.kind === 'leave' && !!type.value?.deducts_quota);
const bal = computed(() => (preview.value?.balance && deducts.value ? formBalance(preview.value.balance, preview.value.days) : null));

const otMinutes = computed(() => {
	const s = parseHM(draft.value.start_time);
	const e = parseHM(draft.value.end_time);
	return s === null || e === null || s === e ? null : { mins: overtimeMinutes(s, e), overnight: e < s };
});

// ---- Receipt ------------------------------------------------------------
const fileInput = useTemplateRef<HTMLInputElement>('fileInput');
const fileUrl = ref<string | null>(null);
watch(
	() => draft.value.file,
	(f) => {
		if (fileUrl.value) URL.revokeObjectURL(fileUrl.value);
		fileUrl.value = f && f.type.startsWith('image/') ? URL.createObjectURL(f) : null;
	},
	{ immediate: true }
);
onBeforeUnmount(() => fileUrl.value && URL.revokeObjectURL(fileUrl.value));
function pick(e: Event) {
	const el = e.currentTarget as HTMLInputElement;
	const f = el.files?.[0];
	if (f) draft.value.file = f;
	el.value = '';
}

const reasonFirst = computed(() => draft.value.kind === 'leave' || draft.value.kind === 'permit');
const reasonLabel = computed(() => (draft.value.kind === 'overtime' || draft.value.kind === 'reimbursement' ? t('requests.form.description') : t('common.reason')));
</script>
