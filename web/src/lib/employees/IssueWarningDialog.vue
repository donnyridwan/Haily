<!-- Issue a warning letter (03.9): level, issue date, validity, reason, optional letter file. -->
<template>
	<Modal v-model:open="open" size="xl" :title="t('employees.warnings.dialog_title', { name: employee.name })" :description="t('employees.warnings.dialog_text', { name: firstName(employee.name) })">
		<form id="issue-warning" class="flex flex-col gap-4" novalidate @submit.prevent="submit">
			<FormSegments v-model="level" :label="t('employees.warnings.level_label')" :options="[1, 2, 3].map((n) => ({ value: n, label: t('employees.warnings.level', { n }) }))" />
			<div class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="issuedOn" type="date" required :label="t('employees.warnings.issued_on')" :error="fieldError('issued_on')" />
				<Select
					v-model="months"
					:label="t('employees.warnings.validity')"
					:options="[3, 6, 12].map((n) => ({ value: n, label: t('employees.warnings.months', { n }) }))"
					:description="validUntil ? t('employees.warnings.until', { date: formatDate(validUntil) }) : undefined"
					:error="fieldError('valid_until')"
					:empty-text="t('common.no_results')"
				/>
			</div>
			<Textarea v-model="reason" required maxlength="1000" :rows="4" :label="t('employees.warnings.reason')" :error="fieldError('reason')" />
			<AttachmentField v-model:file="file" :label="t('employees.warnings.attachment')" />
			<ErrorMessage v-if="fieldError('file')" :message="fieldError('file')" />
			<ErrorMessage v-if="error && !FIELDS.includes(error.field ?? '')" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="issue-warning" :loading="busy">
					<template #prefix><Icon name="flag" :size="14" /></template>
					{{ t('employees.warnings.issue') }}
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, Select, Textarea, TextInput } from 'frappe-ui';
import { upload } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import AttachmentField from '#lib/requests/AttachmentField.vue';
import FormSegments from './FormSegments.vue';
import { errorOf, today } from './labels.js';
import { addMonths, firstName } from './logic.js';

const open = defineModel<boolean>('open', { default: false });
const props = withDefaults(defineProps<{ employee: { id: number; name: string }; level?: number }>(), { level: 1 });
const emit = defineEmits<{ issued: [] }>();

const FIELDS = ['issued_on', 'valid_until', 'reason', 'file', 'level'];
const level = ref(1);
const issuedOn = ref(today());
const months = ref(6);
const reason = ref('');
const file = ref<File | null>(null);
const error = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);

watch(open, (o) => o && (level.value = props.level), { immediate: true });

const validUntil = computed(() => (issuedOn.value ? addMonths(issuedOn.value, months.value) : ''));
const fieldError = (f: string) => (error.value?.field === f ? tError(error.value.code) : undefined);

async function submit() {
	busy.value = true;
	error.value = null;
	try {
		await upload(`/employees/${props.employee.id}/warnings`, { level: level.value, issued_on: issuedOn.value, valid_until: validUntil.value, reason: reason.value, file: file.value });
		toast.show(t('employees.warnings.issued_ok'));
		open.value = false;
		reason.value = '';
		file.value = null;
		issuedOn.value = today();
		emit('issued');
	} catch (err) {
		error.value = errorOf(err);
	} finally {
		busy.value = false;
	}
}
</script>
