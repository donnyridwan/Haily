<!-- 11.6 Public holidays: built-in national list plus the business's own days off. -->
<template>
	<SettingsTitle :title="t('settings.nav.holidays')" :subtitle="t('settings.holidays.subtitle')" />

	<LoadError v-if="error" :code="error" @retry="reload" />
	<p v-else-if="!rows" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<SettingsCard v-else class="max-w-4xl" icon="calendar" :title="t('settings.holidays.card_title', { year })">
		<template #title>
			<div class="flex flex-1 items-center gap-1">
				<Button variant="ghost" :aria-label="t('settings.holidays.prev_year')" @click="year--"><template #icon><Icon name="chevronLeft" :size="14" /></template></Button>
				<h2 class="whitespace-nowrap text-base-semibold text-ink-gray-8">{{ t('settings.holidays.card_title', { year }) }}</h2>
				<Button variant="ghost" :aria-label="t('settings.holidays.next_year')" @click="year++"><template #icon><Icon name="chevronRight" :size="14" /></template></Button>
			</div>
		</template>
		<template #actions>
			<div class="flex flex-wrap gap-2 max-md:w-full">
				<Button :disabled="filling" :label="t('settings.holidays.fill', { year })" @click="fill"><template #prefix><Icon name="refresh" /></template></Button>
				<Button :label="t('common.add')" @click="openEdit(null)"><template #prefix><Icon name="plus" /></template></Button>
			</div>
		</template>

		<p v-if="!rows.length" class="px-4 py-6 text-p-sm text-ink-gray-5">{{ t('settings.holidays.empty', { year }) }}</p>
		<template v-else>
			<div class="flex min-h-9 items-center gap-3 border-b border-outline-gray-1 px-4 text-sm text-ink-gray-5 max-md:hidden">
				<span class="flex-1">{{ t('settings.holidays.col_name') }}</span>
				<span>{{ t('settings.holidays.col_kind') }}</span>
				<span class="w-[70px] text-right">{{ t('settings.holidays.col_observed') }}</span>
				<span class="w-7"></span>
			</div>
			<div v-for="h in rows" :key="h.id" class="flex min-h-[52px] items-center gap-3 border-b border-outline-gray-1 px-4 py-2">
				<span class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="text-base-medium text-ink-gray-8">{{ h.name }}</span>
					<span class="text-sm text-ink-gray-5">{{ formatDate(h.date, { weekday: true }) }}{{ h.location_name ? ` · ${h.location_name}` : '' }}</span>
				</span>
				<span class="whitespace-nowrap text-sm text-ink-gray-5">{{ t(`settings.holidays.kind_${h.kind}`) }}</span>
				<Toggle v-model:checked="h.observed" :label="`${t('settings.holidays.col_observed')} · ${h.name}`" @change="setObserved(h, $event)" />
				<Button variant="ghost" :aria-label="`${t('common.edit')} · ${h.name}`" @click="openEdit(h)"><template #icon><Icon name="edit" /></template></Button>
			</div>
		</template>
		<template #foot><p class="text-p-sm text-ink-gray-5">{{ t('settings.holidays.note') }}</p></template>
	</SettingsCard>

	<Modal v-model:open="open" :title="t(edit?.id ? 'settings.holidays.edit_title' : 'settings.holidays.add_title')" size="md">
		<form v-if="edit" id="holiday-form" class="flex flex-col gap-4" @submit.prevent="save">
			<TextInput v-model="edit.date" type="date" required :label="t('settings.holidays.date')" :aria-invalid="formError?.field === 'date' || undefined" />
			<TextInput v-model="edit.name" required maxlength="100" :label="t('settings.holidays.name')" :aria-invalid="formError?.field === 'name' || undefined" />
			<Select v-model="applies" class="w-full" :label="t('settings.holidays.applies')" :options="appliesOptions" :empty-text="t('common.no_results')" />
			<ErrorMessage v-if="formError" role="alert" :message="tError(formError.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex flex-wrap justify-end gap-2">
				<Button v-if="edit?.id" class="mr-auto" variant="subtle" theme="red" :disabled="saving" :label="t('settings.holidays.delete')" @click="remove"><template #prefix><Icon name="trash" /></template></Button>
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="holiday-form" :disabled="saving" :label="t('common.save')"><template #prefix><Icon name="check" /></template></Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { ApiError, del, patch, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { formatDate, isoDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import SettingsCard from '#lib/settings/SettingsCard.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import Toggle from '#lib/settings/Toggle.vue';
import type { Holiday, Location } from '#lib/settings/types.js';

const year = ref(Number(isoDate(new Date(), session.tz).slice(0, 4)));
const { data: rows, error, reload } = useGet<Holiday[]>(() => `/holidays?year=${year.value}`);
const { data: locations } = useGet<Location[]>('/locations');
const filling = ref(false);

type Edit = { id: number | null; date: string; name: string; location_id: number | null };
const edit = ref<Edit | null>(null);
const open = ref(false);
const formError = ref<{ code: string; field?: string } | null>(null);
const saving = ref(false);

// "Everyone" is '' in the select (its values are strings or numbers), null in the API.
const appliesOptions = computed(() => [{ label: t('settings.holidays.everyone'), value: '' }, ...(locations.value ?? []).map((l) => ({ label: l.name, value: l.id }))]);
const applies = computed({
	get: () => edit.value?.location_id ?? '',
	set: (v: string | number | null) => edit.value && (edit.value.location_id = v === '' || v === null ? null : Number(v))
});

function fail(err: unknown) {
	toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
}
async function setObserved(h: Holiday, v: boolean) {
	try {
		await patch(`/settings/holidays/${h.id}`, { observed: v });
	} catch (err) {
		h.observed = !v;
		fail(err);
	}
}
async function fill() {
	filling.value = true;
	try {
		const { added } = await post<{ added: number }>('/settings/holidays/fill', { year: year.value });
		toast.show(t('settings.holidays.filled', { n: added }));
		await reload();
	} catch (err) {
		fail(err);
	} finally {
		filling.value = false;
	}
}

function openEdit(h: Holiday | null) {
	edit.value = h ? { id: h.id, date: h.date, name: h.name, location_id: h.location_id } : { id: null, date: `${year.value}-01-01`, name: '', location_id: null };
	formError.value = null;
	open.value = true;
}
async function save() {
	const e = edit.value;
	if (!e) return;
	saving.value = true;
	formError.value = null;
	try {
		const body = { date: e.date, name: e.name, location_id: e.location_id };
		if (e.id === null) await post('/settings/holidays', body);
		else await patch(`/settings/holidays/${e.id}`, body);
		open.value = false;
		toast.show(t('common.saved'));
		if (e.date.slice(0, 4) !== String(year.value)) year.value = Number(e.date.slice(0, 4));
		else await reload();
	} catch (err) {
		formError.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
	} finally {
		saving.value = false;
	}
}
async function remove() {
	if (!edit.value?.id) return;
	saving.value = true;
	try {
		await del(`/settings/holidays/${edit.value.id}`);
		open.value = false;
		toast.show(t('settings.holidays.deleted'));
		await reload();
	} catch (err) {
		fail(err);
	} finally {
		saving.value = false;
	}
}
</script>
