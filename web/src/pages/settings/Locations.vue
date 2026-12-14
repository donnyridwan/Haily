<!-- 08.2 Locations (cards with map preview) and 08.3 add/edit dialog. -->
<template>
	<SettingsTitle :title="t('settings.nav.locations')" :subtitle="t('settings.locations.subtitle')">
		<Button variant="solid" :label="t('settings.locations.add')" @click="openForm(null)">
			<template #prefix><Icon name="plus" /></template>
		</Button>
	</SettingsTitle>

	<LoadError v-if="error" :code="error" @retry="reload" />
	<p v-else-if="!rows" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<div v-else-if="!rows.length" class="max-w-3xl rounded-lg border border-outline-gray-2 bg-surface-base">
		<Empty icon="mapPin" :title="t('settings.locations.empty_title')" :text="t('settings.locations.empty_text')">
			<Button variant="solid" :label="t('settings.locations.add')" @click="openForm(null)">
				<template #prefix><Icon name="plus" /></template>
			</Button>
		</Empty>
	</div>
	<template v-else>
		<div class="grid max-w-4xl gap-4 md:grid-cols-2">
			<article v-for="loc in rows" :key="loc.id" class="flex flex-col overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-base">
				<MapView v-if="loc.lat !== null && loc.lng !== null" class="!rounded-none !border-x-0 !border-t-0" :lat="loc.lat" :lng="loc.lng" :radius="loc.radius_m" :height="170" :zoom="zoomFor(loc.radius_m, loc.lat, 170)" />
				<div v-else class="flex h-[170px] flex-col items-center justify-center gap-1.5 border-b border-outline-gray-2 bg-surface-gray-1 text-ink-gray-5">
					<Icon name="mapPinOff" :size="18" />
					<span class="text-p-sm">{{ t('settings.location.no_point') }}</span>
				</div>
				<div class="flex flex-col gap-2 px-4 py-3.5">
					<div class="flex items-center gap-2">
						<h3 class="min-w-0 flex-1 truncate text-lg-medium text-ink-gray-8">{{ loc.name }}</h3>
						<Button :label="t('common.edit')" @click="openForm(loc)">
							<template #prefix><Icon name="edit" /></template>
						</Button>
					</div>
					<p v-if="loc.address" class="text-p-sm text-ink-gray-5">{{ loc.address }}</p>
					<div class="flex flex-wrap gap-4 text-sm text-ink-gray-7">
						<span class="inline-flex items-center gap-1.5"><Icon name="circleDash" :size="14" class="text-ink-gray-5" />{{ t('settings.locations.radius', { n: loc.radius_m }) }}</span>
						<span class="inline-flex items-center gap-1.5"><Icon name="users" :size="14" class="text-ink-gray-5" />{{ t('settings.locations.employees', { n: loc.employee_count }) }}</span>
					</div>
				</div>
			</article>
		</div>
		<Note class="max-w-4xl">{{ t('settings.locations.note') }}</Note>
	</template>

	<Modal v-model:open="open" :title="editing ? t('settings.locations.edit_title') : t('settings.locations.add')" size="xl">
		<form id="loc-form" @submit.prevent="save">
			<LocationForm :key="formKey" v-model="form" :error="formError" id="loc-dialog" />
		</form>
		<ErrorMessage v-if="formError && !['name', 'lat', 'lng', 'radius_m'].includes(formError.field ?? '')" class="mt-3" role="alert" :message="tError(formError.code)" />
		<template #actions="{ close }">
			<div class="flex flex-wrap items-center justify-end gap-2">
				<div v-if="editing" class="mr-auto flex flex-wrap items-center gap-2 max-md:w-full">
					<template v-if="confirmDelete">
						<span class="text-p-sm text-ink-gray-5">{{ t('settings.locations.delete_confirm', { name: editing.name }) }}</span>
						<Button variant="solid" theme="red" :disabled="saving" :label="t('common.delete')" @click="remove" />
					</template>
					<Button v-else variant="ghost" theme="red" :label="t('settings.locations.delete')" @click="confirmDelete = true">
						<template #prefix><Icon name="trash" /></template>
					</Button>
				</div>
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="loc-form" :disabled="saving" :label="t('settings.location.save')">
					<template #prefix><Icon name="check" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { Button, ErrorMessage } from 'frappe-ui';
import { ApiError, del, patch, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, MapView, Modal, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import LocationForm from '#lib/settings/LocationForm.vue';
import Note from '#lib/settings/Note.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import { zoomFor } from '#lib/settings/logic.js';
import type { Location, LocationInput } from '#lib/settings/types.js';

const { data: rows, error, reload } = useGet<Location[]>('/locations');

const open = ref(false);
const editing = ref<Location | null>(null);
const form = ref<LocationInput>({ name: '', address: '', lat: null, lng: null, radius_m: 100 });
const formKey = ref(0);
const formError = ref<{ code: string; field?: string } | null>(null);
const saving = ref(false);
const confirmDelete = ref(false);

function openForm(loc: Location | null) {
	editing.value = loc;
	form.value = loc
		? { name: loc.name, address: loc.address, lat: loc.lat, lng: loc.lng, radius_m: loc.radius_m }
		: { name: '', address: '', lat: null, lng: null, radius_m: 100 };
	formError.value = null;
	confirmDelete.value = false;
	formKey.value++;
	open.value = true;
}

async function save() {
	saving.value = true;
	formError.value = null;
	const body = { ...form.value, radius_m: Number(form.value.radius_m) || 100 };
	try {
		if (editing.value) await patch(`/settings/locations/${editing.value.id}`, body);
		else await post('/settings/locations', body);
		open.value = false;
		toast.show(t('common.saved'));
		await Promise.all([reload(), session.refresh()]);
	} catch (err) {
		formError.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
	} finally {
		saving.value = false;
	}
}

async function remove() {
	if (!editing.value) return;
	saving.value = true;
	try {
		await del(`/settings/locations/${editing.value.id}`);
		open.value = false;
		await Promise.all([reload(), session.refresh()]);
	} catch (err) {
		formError.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		confirmDelete.value = false;
	} finally {
		saving.value = false;
	}
}
</script>
