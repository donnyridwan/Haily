<!-- 04.4 Mark a day as Alfa (unexcused), or remove the mark. -->
<template>
	<Modal v-model:open="open" size="md" :title="title" :description="description">
		<form v-if="target" id="alfa-form" class="flex flex-col gap-4" @submit.prevent="save">
			<Alert v-if="!target.unmark" theme="blue" :description="t('attendance.alfa.note')" />
			<TextInput v-model="note" :label="`${t('attendance.alfa.field')} ${t('common.optional')}`" maxlength="300" />
			<ErrorMessage v-if="error" :message="tError(error)" />
		</form>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="open = false" />
				<Button variant="solid" theme="red" type="submit" form="alfa-form" :loading="busy" :label="t(target?.unmark ? 'attendance.alfa.unmark_confirm' : 'attendance.alfa.confirm')">
					<template #prefix><Icon name="flag" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script lang="ts">
export type AlfaTarget = { employee_id: number; name: string; date: string; unmark: boolean };
</script>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Alert, Button, ErrorMessage, TextInput } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ target: AlfaTarget | null }>();
const emit = defineEmits<{ saved: [] }>();

const note = ref('');
const error = ref<string | null>(null);
const busy = ref(false);

watch(open, (o) => {
	if (o) (note.value = ''), (error.value = null);
});

const title = computed(() => (props.target ? t(props.target.unmark ? 'attendance.alfa.unmark_title' : 'attendance.alfa.title', { name: props.target.name }) : ''));
const description = computed(() =>
	props.target ? t(props.target.unmark ? 'attendance.alfa.unmark_sub' : 'attendance.alfa.sub', { date: formatDate(props.target.date, { weekday: 'long' }) }) : undefined
);

async function save() {
	const target = props.target;
	if (!target) return;
	busy.value = true;
	error.value = null;
	try {
		await post('/attendance/alfa', { employee_id: target.employee_id, work_date: target.date, reason: note.value || null, unexcused: !target.unmark });
		toast.show(t(target.unmark ? 'attendance.alfa.removed' : 'attendance.alfa.saved'), 'ok');
		open.value = false;
		emit('saved');
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}
</script>
