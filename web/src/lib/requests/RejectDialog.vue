<!-- Reject a pending request, or cancel an approved one (05.3), with a required reason (05.4 dialog on laptop, 10.4 bottom sheet on phone). -->
<template>
	<Sheet v-if="row" v-model:open="open" dialog-on-laptop :title="t(`requests.${k}_title`, { kind: kindLabel(row).toLocaleLowerCase(), name: row.employee_name })" :subtitle="subtitle">
		<form class="flex flex-col gap-4" @submit.prevent="submit">
			<Textarea v-model="note" :label="t(`requests.${k}_reason`)" :description="t(`requests.${k}_help`, { name: first })" :error="error" :rows="3" maxlength="500" required />
			<div class="flex flex-col gap-2.5 md:flex-row-reverse">
				<Button variant="solid" :theme="viewport.phone ? 'gray' : 'red'" :size="viewport.phone ? 'lg' : 'sm'" type="submit" :loading="busy" :disabled="!note.trim()">
					<template v-if="!viewport.phone" #prefix><Icon name="x" /></template>
					{{ t(`requests.${k}_submit`) }}
				</Button>
				<Button variant="subtle" :size="viewport.phone ? 'lg' : 'sm'" @click="open = false">{{ t('common.cancel') }}</Button>
			</div>
		</form>
	</Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, Textarea } from 'frappe-ui';
import { post, ApiError } from '#lib/api/client.js';
import { Icon } from '#lib/components/index.js';
import { formatRange } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';
import Sheet from './Sheet.vue';
import { kindLabel, requestTitle, typeName } from './logic.js';
import type { RequestRow } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = withDefaults(defineProps<{ row: RequestRow | null; cancel?: boolean }>(), { cancel: false });
const emit = defineEmits<{ done: [] }>();
const k = computed(() => (props.cancel ? 'cancel_approved' : 'reject'));

const note = ref('');
const busy = ref(false);
const error = ref('');
watch(open, (o) => {
	if (o) (note.value = ''), (error.value = '');
});

const first = computed(() => props.row?.employee_name.split(' ')[0] ?? '');
const subtitle = computed(() => {
	const r = props.row;
	if (!r) return '';
	return r.kind === 'leave' || r.kind === 'permit' ? `${typeName(r)} · ${formatRange(r.start_date, r.end_date)}` : requestTitle(r);
});

async function submit() {
	if (!props.row || !note.value.trim()) return;
	busy.value = true;
	error.value = '';
	try {
		await post(`/requests/${props.row.id}/${props.cancel ? 'cancel' : 'reject'}`, { note: note.value.trim() });
		open.value = false;
		emit('done');
	} catch (err) {
		error.value = tError(err instanceof ApiError ? err.code : null);
	} finally {
		busy.value = false;
	}
}
</script>
