<!-- 11.5 Offboarding: last day, reason, assets to hand back. Replaces plain deactivation. -->
<template>
	<Modal v-model:open="open" size="xl" :title="t('employees.offboard.title', { name: employee?.name ?? '' })" :description="t('employees.offboard.text', { name: firstName(employee?.name ?? '') })">
		<form id="offboard-form" class="flex flex-col gap-4" @submit.prevent="submit">
			<TextInput v-model="lastDay" type="date" required :label="t('employees.offboard.last_day')" :error="error?.field === 'last_day' ? tError(error.code) : undefined" />
			<Select v-model="reason" :label="t('employees.offboard.reason')" :options="REASONS.map((r) => ({ value: r, label: t(`employees.exit_reason.${r}`) }))" :empty-text="t('common.no_results')" />
			<TextInput v-model="note" maxlength="300" :label="`${t('employees.offboard.note')} ${t('common.optional')}`" />
			<fieldset v-if="held.length" class="flex flex-col gap-2">
				<legend class="mb-1.5 text-sm text-ink-gray-6">{{ t('employees.offboard.assets') }}</legend>
				<Checkbox v-for="a in held" :key="a.id" :label="a.note ? `${a.name} · ${a.note}` : a.name" :model-value="returned.includes(a.id)" @update:model-value="toggle(a.id)" />
				<p class="text-p-sm text-ink-gray-5">{{ t('employees.offboard.assets_help') }}</p>
			</fieldset>
			<ul class="flex flex-col gap-2 rounded-lg bg-surface-gray-1 p-3">
				<li v-for="k in ['c1', 'c2', 'c3']" :key="k" class="flex gap-2 text-p-sm text-ink-gray-7">
					<Icon name="check" :size="15" class="mt-0.5 text-ink-gray-5" /><span>{{ t(`employees.offboard.${k}`) }}</span>
				</li>
			</ul>
			<ErrorMessage v-if="error && error.field !== 'last_day'" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" theme="red" type="submit" form="offboard-form" :loading="busy">
					<template #prefix><Icon name="userX" :size="14" /></template>
					{{ t('employees.offboard.confirm') }}
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import { Button, Checkbox, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { get, post } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { errorOf, today } from './labels.js';
import { firstName } from './logic.js';
import type { Asset } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ employee: { id: number; name: string } | null }>();
const emit = defineEmits<{ done: [] }>();

const REASONS = ['resigned', 'contract_end', 'dismissed', 'other'] as const;
const lastDay = ref(today());
const reason = ref<(typeof REASONS)[number]>('resigned');
const note = ref('');
const held = ref<Asset[]>([]);
const returned = ref<number[]>([]);
const error = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);

watch(open, (o) => {
	if (!o || !props.employee) return;
	error.value = null;
	returned.value = [];
	get<Asset[]>(`/employees/${props.employee.id}/assets`)
		.then((a) => (held.value = a.filter((x) => !x.returned_on)))
		.catch(() => (held.value = []));
});

function toggle(id: number) {
	returned.value = returned.value.includes(id) ? returned.value.filter((x) => x !== id) : [...returned.value, id];
}

async function submit() {
	if (!props.employee) return;
	busy.value = true;
	error.value = null;
	try {
		const r = await post<{ scheduled: boolean }>(`/employees/${props.employee.id}/offboard`, { last_day: lastDay.value, reason: reason.value, note: note.value.trim() || null, returned: returned.value });
		toast.show(t(r.scheduled ? 'employees.offboard.scheduled' : 'employees.offboard.done', { date: formatDate(lastDay.value) }));
		open.value = false;
		note.value = '';
		emit('done');
	} catch (err) {
		error.value = errorOf(err);
	} finally {
		busy.value = false;
	}
}
</script>
