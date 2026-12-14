<!-- Admin files a request for an employee (05.5): approved at once and logged. -->
<template>
	<Modal v-model:open="open" :title="t('requests.create_title')" size="lg">
		<div class="flex flex-col gap-4">
			<Select
				id="cr-emp"
				v-model="employeeId"
				:label="t('requests.employee')"
				:placeholder="t('requests.pick_employee')"
				:options="active.map((e) => ({ value: e.id, label: e.position ? `${e.name} · ${e.position}` : e.name }))"
				:empty-text="t('common.no_results')"
				:error="error?.field === 'employee_id' ? tError(error.code) : ''"
			/>
			<div class="flex flex-col gap-1.5">
				<span class="text-sm leading-tighter text-ink-gray-6">{{ t('requests.form.type') }}</span>
				<TabButtons v-model="kind" fluid :options="KINDS.map((k) => ({ value: k, label: t(`requests.kind_short.${k}`) }))" />
			</div>
			<RequestFields
				:key="draft.kind"
				v-model:draft="draft"
				v-model:preview="preview"
				:leave-types="leaveTypes"
				:categories="categories"
				:employee-id="employeeId"
				for-employee
				:employee-name="employee?.name ?? ''"
				:error="error"
				uid="cr"
			/>
			<Alert :icon="false" :description="t('requests.create_note')" />
			<ErrorMessage :message="generalError" />
		</div>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button variant="subtle" @click="close">{{ t('common.cancel') }}</Button>
				<Button variant="solid" :loading="busy" :disabled="!draftComplete(draft)" @click="save">
					<template #prefix><Icon name="check" /></template>
					{{ t('requests.save_approve') }}
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Alert, Button, ErrorMessage, Select, TabButtons } from 'frappe-ui';
import { upload, ApiError } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { isoDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import RequestFields from './RequestFields.vue';
import { draftComplete, draftFields, emptyDraft } from './logic.js';
import { KINDS, type Category, type Draft, type FormKind, type LeaveType, type PickEmployee, type Preview } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ employees: PickEmployee[]; leaveTypes: LeaveType[]; categories: Category[] }>();
const emit = defineEmits<{ saved: [id: number] }>();

const today = () => isoDate(new Date(), session.tz);
const employeeId = ref<number | null>(null);
const draft = ref<Draft>(emptyDraft('leave', today()));
const preview = ref<Preview | null>(null);
const error = ref<ApiError | null>(null);
const busy = ref(false);

const active = computed(() => props.employees.filter((e) => e.active));
const employee = computed(() => active.value.find((e) => e.id === employeeId.value));
const kind = computed({
	get: () => draft.value.kind,
	set: (k) => {
		draft.value.kind = k as FormKind;
		// Reset the per-kind error when the kind changes.
		error.value = null;
	}
});

watch(open, (o) => {
	if (!o) return;
	draft.value = emptyDraft('leave', today());
	employeeId.value = null;
	error.value = null;
});

const generalError = computed(() => (error.value && (!error.value.field || error.value.field === 'kind') ? tError(error.value.code) : ''));

async function save() {
	if (!employeeId.value) {
		error.value = new ApiError(400, 'validation.required', 'employee_id');
		return;
	}
	busy.value = true;
	error.value = null;
	try {
		const r = await upload<{ id: number }>('/requests', draftFields(draft.value, { employee_id: employeeId.value }));
		toast.show(t('requests.created'));
		open.value = false;
		emit('saved', r.id);
	} catch (e) {
		error.value = e instanceof ApiError ? e : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}
</script>
