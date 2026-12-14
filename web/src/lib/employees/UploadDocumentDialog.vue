<!-- Upload a document (03.7): file, type, contract dates (contracts only), note. -->
<template>
	<Modal v-model:open="open" size="xl" :title="t('employees.docs.upload')" :description="t('employees.docs.dialog_text', { name: employee.name, first: firstName(employee.name) })">
		<form id="upload-doc" class="flex flex-col gap-4" novalidate @submit.prevent="submit">
			<input ref="input" class="sr-only" type="file" accept="application/pdf,image/jpeg,image/png,image/webp" tabindex="-1" :aria-label="t('employees.docs.choose')" @change="onPick" />
			<div class="flex flex-col gap-1.5">
				<button
					type="button"
					:class="['flex flex-col items-center gap-1 rounded-lg border border-dashed px-4 py-6 text-center', dragging ? 'border-outline-gray-5 bg-surface-gray-2' : fileErr ? 'border-outline-red-3' : 'border-outline-gray-3 hover:bg-surface-gray-1']"
					@click="input?.click()"
					@dragover.prevent="dragging = true"
					@dragleave="dragging = false"
					@drop.prevent="(dragging = false), pick($event.dataTransfer?.files[0])"
				>
					<Icon name="upload" :size="20" class="text-ink-gray-5" />
					<span class="break-all text-base-medium text-ink-gray-8">{{ file?.name ?? t('employees.docs.choose') }}</span>
					<span class="text-sm text-ink-gray-5">{{ file ? t('employees.docs.replace', { size: fileSize(file.size, i18n.locale) }) : t('employees.docs.choose_hint') }}</span>
				</button>
				<ErrorMessage v-if="fileErr" :message="fileErr" />
			</div>
			<Select v-model="docType" :label="t('employees.docs.doc_type')" :options="DOC_TYPES.map((d) => ({ value: d as string, label: docTypeLabel(d) }))" :empty-text="t('common.no_results')" />
			<div v-if="docType === 'contract'" class="grid gap-4 sm:grid-cols-2">
				<TextInput v-model="start" type="date" :label="t('employees.docs.start')" :error="fieldError('contract_start')" />
				<TextInput v-model="end" type="date" :min="start || undefined" :label="t('employees.docs.end')" :error="fieldError('contract_end')" />
			</div>
			<p class="-mt-2 text-p-sm text-ink-gray-5">{{ t('employees.docs.dates_help') }}</p>
			<TextInput v-model="note" maxlength="500" :label="`${t('employees.docs.note')} ${t('common.optional')}`" />
			<ErrorMessage v-if="error && !FIELDS.includes(error.field ?? '')" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="upload-doc" :loading="busy">
					<template #prefix><Icon name="upload" :size="14" /></template>
					{{ t('common.upload') }}
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue';
import { Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { upload } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { docTypeLabel, errorOf } from './labels.js';
import { fileSize, firstName } from './logic.js';
import { DOC_TYPES } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ employee: { id: number; name: string } }>();
const emit = defineEmits<{ uploaded: [] }>();

const MAX = 10 * 1024 * 1024;
const FIELDS = ['file', 'contract_start', 'contract_end'];
const input = useTemplateRef<HTMLInputElement>('input');
const file = ref<File | null>(null);
const docType = ref<string>('contract');
const start = ref('');
const end = ref('');
const note = ref('');
const error = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);
const dragging = ref(false);

const fieldError = (f: string) => (error.value?.field === f ? tError(error.value.code) : undefined);
const fileErr = computed(() => fieldError('file'));

function pick(f: File | null | undefined) {
	if (!f) return;
	error.value = f.size > MAX ? { code: 'upload.too_large', field: 'file' } : null;
	file.value = f.size > MAX ? null : f;
}
function onPick(e: Event) {
	const el = e.currentTarget as HTMLInputElement;
	pick(el.files?.[0]);
	el.value = '';
}

async function submit() {
	if (!file.value) return void (error.value = { code: 'validation.required', field: 'file' });
	busy.value = true;
	error.value = null;
	try {
		const contract = docType.value === 'contract';
		await upload(`/employees/${props.employee.id}/documents`, {
			file: file.value,
			doc_type: docType.value,
			note: note.value,
			contract_start: contract ? start.value : null,
			contract_end: contract ? end.value : null
		});
		toast.show(t('employees.docs.uploaded'));
		open.value = false;
		file.value = null;
		start.value = end.value = note.value = '';
		emit('uploaded');
	} catch (err) {
		error.value = errorOf(err);
	} finally {
		busy.value = false;
	}
}
</script>
