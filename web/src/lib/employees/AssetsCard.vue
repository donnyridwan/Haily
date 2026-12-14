<!-- 11.4 Assets an employee holds: records only (no stock or prices). -->
<template>
	<ProfileCard icon="layers" :title="t('employees.assets.title')" :count="held" flush>
		<template #right>
			<Button variant="solid" @click="openEdit(null)">
				<template #prefix><Icon name="plus" :size="14" /></template>
				{{ t('employees.assets.add') }}
			</Button>
		</template>
		<LoadError v-if="loadError" class="m-4" :code="loadError" @retry="load" />
		<Empty v-else-if="!rows.length" icon="layers" :title="t('employees.assets.empty')" :text="t('employees.assets.empty_text')" />
		<List v-else class="list-row-px-4" :columns="{ base: ['minmax(0,1fr)', 'auto', '32px'], md: ['minmax(0,1fr)', '140px', '110px', '130px', '32px'] }">
			<ListHeader v-if="!viewport.phone">
				<ListHeaderCell>{{ t('employees.assets.col_name') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.assets.col_note') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.assets.col_handed') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.assets.col_status') }}</ListHeaderCell>
				<ListHeaderCell><span class="sr-only">{{ t('employees.detail.more') }}</span></ListHeaderCell>
			</ListHeader>
			<ListRow v-for="a in rows" :key="a.id" class="min-h-12">
				<ListCell class="gap-2">
					<Icon name="layers" :size="14" class="text-ink-gray-5 max-md:hidden" />
					<span class="flex min-w-0 flex-col">
						<span class="truncate text-base text-ink-gray-8">{{ a.name }}</span>
						<span class="truncate text-sm text-ink-gray-5 md:hidden">{{ [a.note, formatDate(a.handed_on)].filter(Boolean).join(' · ') }}</span>
					</span>
				</ListCell>
				<ListCell class="truncate text-base text-ink-gray-5 max-md:hidden">{{ a.note || '–' }}</ListCell>
				<ListCell class="text-base text-ink-gray-7 max-md:hidden">{{ formatDate(a.handed_on) }}</ListCell>
				<ListCell>
					<StatusBadge :tone="a.returned_on ? 'gray' : 'green'" :label="a.returned_on ? t('employees.assets.returned_on', { date: formatDate(a.returned_on) }) : t('employees.assets.held')" />
				</ListCell>
				<ListCell class="justify-end">
					<Menu :label="t('employees.assets.menu', { name: a.name })" :items="menuFor(a)" />
				</ListCell>
			</ListRow>
		</List>
	</ProfileCard>

	<Modal v-model:open="open" size="md" :title="t(edit?.id ? 'employees.assets.edit_title' : 'employees.assets.add_title')">
		<form v-if="edit" id="asset-form" class="flex flex-col gap-4" @submit.prevent="save">
			<TextInput v-model="edit.name" required maxlength="100" :label="t('employees.assets.col_name')" :placeholder="t('employees.assets.name_ph')" :error="error?.field === 'name' ? tError(error.code) : undefined" />
			<TextInput v-model="edit.note" maxlength="200" :label="`${t('employees.assets.col_note')} ${t('common.optional')}`" :placeholder="t('employees.assets.note_ph')" />
			<TextInput v-model="edit.handed_on" type="date" required :label="t('employees.assets.col_handed')" />
			<TextInput v-if="edit.id !== null && edit.returned_on" v-model="edit.returned_on" type="date" :label="t('employees.assets.returned')" />
			<ErrorMessage v-if="error && error.field !== 'name'" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="asset-form" :loading="busy">
					<template #prefix><Icon name="check" :size="14" /></template>
					{{ t('common.save') }}
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, TextInput } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow } from 'frappe-ui/list';
import { del, get, patch, post } from '#lib/api/client.js';
import { Empty, Icon, Modal, StatusBadge, toast } from '#lib/components/index.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';
import LoadError from '#lib/settings/LoadError.vue';
import { errorOf, today } from './labels.js';
import Menu, { type MenuItem } from './Menu.vue';
import ProfileCard from './ProfileCard.vue';
import type { Asset } from './types.js';

const props = defineProps<{ employeeId: number }>();

type Edit = { id: number | null; name: string; note: string; handed_on: string; returned_on: string };
const rows = ref<Asset[]>([]);
const loadError = ref<string | null>(null);
const edit = ref<Edit | null>(null);
const open = ref(false);
const error = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);

async function load() {
	try {
		rows.value = await get<Asset[]>(`/employees/${props.employeeId}/assets`);
		loadError.value = null;
	} catch (err) {
		loadError.value = errorOf(err).code;
	}
}
watch(() => props.employeeId, load, { immediate: true });

const held = computed(() => rows.value.filter((a) => !a.returned_on).length);

function menuFor(a: Asset): MenuItem[] {
	return [
		a.returned_on
			? { label: t('employees.assets.mark_held'), icon: 'refresh', onClick: () => markReturned(a, false) }
			: { label: t('employees.assets.mark_returned'), icon: 'check', onClick: () => markReturned(a, true) },
		{ label: t('common.edit'), icon: 'edit', onClick: () => openEdit(a) },
		{ label: t('common.delete'), icon: 'trash', danger: true, onClick: () => remove(a) }
	];
}

function openEdit(a: Asset | null) {
	edit.value = a ? { id: a.id, name: a.name, note: a.note, handed_on: a.handed_on, returned_on: a.returned_on ?? '' } : { id: null, name: '', note: '', handed_on: today(), returned_on: '' };
	error.value = null;
	open.value = true;
}

async function save() {
	const e = edit.value;
	if (!e) return;
	busy.value = true;
	error.value = null;
	try {
		const body = { name: e.name, note: e.note, handed_on: e.handed_on };
		if (e.id === null) await post(`/employees/${props.employeeId}/assets`, body);
		else await patch(`/assets/${e.id}`, { ...body, returned_on: e.returned_on || null });
		open.value = false;
		toast.show(t('common.saved'));
		load();
	} catch (err) {
		error.value = errorOf(err);
	} finally {
		busy.value = false;
	}
}

async function markReturned(a: Asset, returned: boolean) {
	try {
		await patch(`/assets/${a.id}`, { returned_on: returned ? today() : null });
		load();
	} catch (err) {
		toast.show(tError(errorOf(err).code), 'error');
	}
}

async function remove(a: Asset) {
	try {
		await del(`/assets/${a.id}`);
		toast.show(t('employees.assets.deleted'));
		load();
	} catch (err) {
		toast.show(tError(errorOf(err).code), 'error');
	}
}
</script>
