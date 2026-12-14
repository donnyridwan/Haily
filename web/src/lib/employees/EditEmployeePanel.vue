<!-- Edit an employee's details (opened by "Ubah data"). Sends only the changed fields. -->
<template>
	<Modal v-model:open="open" size="2xl" :title="t('employees.detail.edit_title')">
		<form id="edit-employee" class="flex flex-col gap-4" novalidate @submit.prevent="submit">
			<h3 class="text-base-medium text-ink-gray-8">{{ t('employees.detail.work') }}</h3>
			<TextInput v-model="f.name" :label="t('employees.form.full_name')" :error="fieldError('name')" />
			<TextInput v-model="f.position" :label="t('employees.form.position')" :error="fieldError('position')" />
			<div class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="f.employee_no" :label="opt('employees.form.employee_no')" :error="fieldError('employee_no')" />
				<TextInput v-model="f.join_date" type="date" :label="t('employees.form.join_date')" :error="fieldError('join_date')" />
			</div>
			<div class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="f.probation_end" type="date" :label="opt('employees.form.probation_end')" :error="fieldError('probation_end')" />
				<Select v-model="locationId" :label="t('employees.form.location')" :options="locationOptions" :error="fieldError('location_id')" :empty-text="t('common.no_results')" />
			</div>
			<FormSegments v-model="f.employment_type" :label="t('employees.form.type')" :options="typeOptions" />

			<h3 class="mt-2 text-base-medium text-ink-gray-8">{{ t('employees.detail.personal') }}</h3>
			<div class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="f.phone" :label="t('employees.form.phone')" inputmode="tel" :error="fieldError('phone')" />
				<TextInput v-model="f.email" type="email" :label="t('employees.form.email')" inputmode="email" :error="fieldError('email')" />
			</div>
			<p class="-mt-2 text-p-sm text-ink-gray-5">{{ t('employees.form.login_help') }}</p>
			<TextInput v-model="f.birth_date" type="date" :label="opt('employees.form.birth_date')" :error="fieldError('birth_date')" />
			<Textarea v-model="f.address" :label="opt('employees.form.address')" maxlength="300" :error="fieldError('address')" />
			<div class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="f.emergency_name" :label="opt('employees.form.emergency_name')" :error="fieldError('emergency_name')" />
				<TextInput v-model="f.emergency_phone" :label="opt('employees.form.emergency_phone')" inputmode="tel" :error="fieldError('emergency_phone')" />
			</div>
			<div class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="f.bank_name" :label="opt('employees.form.bank_name')" :error="fieldError('bank_name')" />
				<TextInput v-model="f.bank_account" :label="opt('employees.form.bank_account')" inputmode="numeric" :error="fieldError('bank_account')" />
			</div>
			<TextInput v-model="f.bank_holder" :label="opt('employees.form.bank_holder')" :error="fieldError('bank_holder')" />
			<ErrorMessage v-if="error && !KNOWN.includes(error.field ?? '')" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="edit-employee" :loading="busy" :label="t('common.save')" />
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, Select, Textarea, TextInput } from 'frappe-ui';
import { patch } from '#lib/api/client.js';
import { Modal, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import FormSegments from './FormSegments.vue';
import { errorOf, typeLabel } from './labels.js';
import { formatPhone } from './logic.js';
import { EMPLOYMENT_TYPES, type EmployeeDetail, type Location } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ employee: EmployeeDetail; locations: Location[] }>();
const emit = defineEmits<{ saved: [] }>();

type Key = 'name' | 'position' | 'employee_no' | 'join_date' | 'probation_end' | 'employment_type' | 'phone' | 'email' | 'birth_date' | 'address' | 'emergency_name' | 'emergency_phone' | 'bank_name' | 'bank_account' | 'bank_holder';
type Form = Record<Key, string>;
const KNOWN = ['name', 'position', 'employee_no', 'join_date', 'probation_end', 'phone', 'email', 'birth_date', 'address', 'emergency_name', 'emergency_phone', 'bank_name', 'bank_account', 'bank_holder', 'location_id'];

const f = ref<Form>({} as Form);
let initial: Form = {} as Form;
const locationId = ref(0);
const error = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);

const locationOptions = computed(() => props.locations.map((l) => ({ label: l.name, value: l.id })));
const typeOptions = EMPLOYMENT_TYPES.map((v) => ({ value: v as string, label: typeLabel(v) }));
const opt = (key: string) => `${t(key)} ${t('common.optional')}`;
const fieldError = (k: string) => (error.value?.field === k ? tError(error.value.code) : undefined);

// Fill the form each time the dialog opens.
watch(
	open,
	(isOpen) => {
		if (!isOpen) return;
		const e = props.employee;
		const next: Form = {
			name: e.name,
			position: e.position,
			employee_no: e.employee_no ?? '',
			join_date: e.join_date,
			probation_end: e.probation_end ?? '',
			employment_type: e.employment_type,
			phone: formatPhone(e.phone),
			email: e.email ?? '',
			birth_date: e.birth_date ?? '',
			address: e.address ?? '',
			emergency_name: e.emergency_name ?? '',
			emergency_phone: e.emergency_phone ?? '',
			bank_name: e.bank_name ?? '',
			bank_account: e.bank_account ?? '',
			bank_holder: e.bank_holder ?? ''
		};
		f.value = next;
		initial = { ...next };
		locationId.value = e.location_id;
		error.value = null;
	},
	{ immediate: true }
);

async function submit() {
	busy.value = true;
	error.value = null;
	try {
		// Send only what changed, so the activity log names the right fields.
		const body: Record<string, string | number> = {};
		for (const k of Object.keys(f.value) as Key[]) if (f.value[k] !== initial[k]) body[k] = f.value[k];
		if (locationId.value !== props.employee.location_id) body.location_id = locationId.value;
		if (Object.keys(body).length) await patch(`/employees/${props.employee.id}`, body);
		toast.show(t('employees.detail.saved'));
		open.value = false;
		emit('saved');
	} catch (err) {
		error.value = errorOf(err);
	} finally {
		busy.value = false;
	}
}
</script>
