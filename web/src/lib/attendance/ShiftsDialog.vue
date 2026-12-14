<!-- 04.7 Manage shifts: list, add, edit, delete. Overnight shifts (end before start) get a "Past midnight" badge. -->
<template>
	<Modal v-model:open="open" size="xl" :title="t('attendance.manage_shifts')" :description="t('attendance.shifts.sub')">
		<div class="flex flex-col gap-5">
			<ul v-if="shifts.length" class="divide-y divide-outline-gray-1 rounded-lg border border-outline-gray-2">
				<li v-for="s in shifts" :key="s.id" class="flex min-h-[52px] flex-wrap items-center gap-2.5 px-3.5 py-1.5">
					<template v-if="confirmDelete === s.id">
						<span class="min-w-0 flex-1 text-sm text-ink-gray-8">{{ t('attendance.shifts.delete_confirm', { name: s.name }) }}</span>
						<Button :label="t('common.cancel')" @click="confirmDelete = null" />
						<Button variant="solid" theme="red" :loading="busy" :label="t('common.delete')" @click="remove(s)">
							<template #prefix><Icon name="trash" :size="14" /></template>
						</Button>
					</template>
					<template v-else>
						<span :class="['size-3 flex-none rounded-sm border border-outline-gray-2', swatch({ kind: 'shift', shift_id: s.id }, ids)]"></span>
						<span class="text-base-medium text-ink-gray-8">{{ s.name }}</span>
						<span class="font-mono text-xs text-ink-gray-7">{{ hours(s, i18n.locale, ' – ') }}</span>
						<StatusBadge v-if="isOvernight(s.start_min, s.end_min)" :label="t('attendance.shifts.overnight')" />
						<span class="flex-1"></span>
						<Button variant="ghost" :aria-label="t('attendance.shifts.edit', { name: s.name })" @click="edit(s)">
							<template #icon><Icon name="edit" /></template>
						</Button>
						<Button variant="ghost" :aria-label="t('attendance.shifts.delete', { name: s.name })" @click="confirmDelete = s.id">
							<template #icon><Icon name="trash" /></template>
						</Button>
					</template>
				</li>
			</ul>
			<p v-else class="text-p-sm text-ink-gray-5">{{ t('attendance.shifts.empty') }}</p>

			<form class="flex flex-col gap-2.5" @submit.prevent="save">
				<p class="text-base-medium text-ink-gray-8">{{ editing ? t('attendance.shifts.edit_title', { name: editing.name }) : t('attendance.shifts.add_title') }}</p>
				<div class="flex flex-wrap items-end gap-2.5">
					<TextInput v-model="name" class="min-w-[140px] flex-1" :label="t('attendance.shifts.name')" :placeholder="t('attendance.shifts.name_ph')" maxlength="40" required :aria-invalid="error?.field === 'name' || undefined" />
					<TextInput v-model="start" type="time" class="w-32" :label="t('attendance.shifts.in')" required :aria-invalid="error?.field === 'start_min' || undefined" />
					<TextInput v-model="end" type="time" class="w-32" :label="t('attendance.shifts.out')" required :aria-invalid="error?.field === 'end_min' || undefined" />
					<Button type="submit" :loading="busy" :label="editing ? t('attendance.shifts.save') : t('attendance.shifts.add')">
						<template #prefix><Icon :name="editing ? 'check' : 'plus'" :size="14" /></template>
					</Button>
				</div>
				<div v-if="overnightNew || editing" class="flex items-center gap-2">
					<StatusBadge v-if="overnightNew" :label="t('attendance.shifts.overnight')" />
					<Button v-if="editing" variant="ghost" :label="t('common.cancel')" @click="reset" />
				</div>
				<ErrorMessage v-if="error" :message="tError(error.code)" />
			</form>
		</div>
		<template #actions>
			<div class="flex justify-end">
				<Button variant="solid" :label="t('common.done')" @click="open = false" />
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, TextInput } from 'frappe-ui';
import { ApiError, del, patch, post } from '#lib/api/client.js';
import { Icon, Modal, StatusBadge, toast } from '#lib/components/index.js';
import { parseHM, toTimeInput } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { hours, isOvernight, swatch } from './week.js';
import type { Shift } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ shifts: Shift[] }>();
const emit = defineEmits<{ change: [] }>();

const editing = ref<Shift | null>(null);
const name = ref('');
const start = ref('08:00');
const end = ref('17:00');
const error = ref<ApiError | null>(null);
const busy = ref(false);
const confirmDelete = ref<number | null>(null);

function reset() {
	editing.value = null;
	name.value = '';
	start.value = '08:00';
	end.value = '17:00';
	error.value = null;
}
watch(open, (o) => {
	if (o) reset(), (confirmDelete.value = null);
});

function edit(s: Shift) {
	editing.value = s;
	name.value = s.name;
	start.value = toTimeInput(s.start_min);
	end.value = toTimeInput(s.end_min);
	error.value = null;
	confirmDelete.value = null;
}

async function save() {
	const body = { name: name.value, start_min: parseHM(start.value) ?? -1, end_min: parseHM(end.value) ?? -1 };
	busy.value = true;
	error.value = null;
	try {
		if (editing.value) await patch(`/shifts/${editing.value.id}`, body);
		else await post('/shifts', body);
		toast.show(t('attendance.shifts.saved'), 'ok');
		reset();
		emit('change');
	} catch (err) {
		error.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}

async function remove(s: Shift) {
	busy.value = true;
	try {
		await del(`/shifts/${s.id}`);
		toast.show(t('attendance.shifts.deleted'), 'ok');
		confirmDelete.value = null;
		if (editing.value?.id === s.id) reset();
		emit('change');
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	} finally {
		busy.value = false;
	}
}

const ids = computed(() => props.shifts.map((s) => s.id));
const overnightNew = computed(() => {
	const a = parseHM(start.value);
	const b = parseHM(end.value);
	return a !== null && b !== null && a !== b && isOvernight(a, b);
});
</script>
