<!-- Setup 3 · location. Creates (or updates, when resuming) the first location. -->
<template>
	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!value" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<form v-else id="step-form" class="flex flex-col gap-4" @submit.prevent="submit">
		<LocationForm v-model="value" variant="wizard" :error="error" id="setup-loc" />
		<ErrorMessage v-if="error && !['name', 'lat', 'lng', 'radius_m'].includes(error.field ?? '')" :message="tError(error.code)" />
	</form>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { ErrorMessage } from 'frappe-ui';
import { ApiError, get, patch, post } from '#lib/api/client.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import LocationForm from '#lib/settings/LocationForm.vue';
import type { Location, LocationInput } from '#lib/settings/types.js';
import { ensureOwnEmployee } from './own-employee.js';

const busy = defineModel<boolean>('busy', { default: false });
const emit = defineEmits<{ done: [] }>();

const value = ref<LocationInput | null>(null);
const existing = ref<number | null>(null);
const loadError = ref<string | null>(null);
const error = ref<{ code: string; field?: string } | null>(null);

async function load() {
	loadError.value = null;
	try {
		const first = (await get<Location[]>('/locations'))[0];
		existing.value = first?.id ?? null;
		value.value = first
			? { name: first.name, address: first.address, lat: first.lat, lng: first.lng, radius_m: first.radius_m }
			: { name: '', address: '', lat: null, lng: null, radius_m: 100 };
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

async function submit() {
	if (!value.value) return;
	busy.value = true;
	error.value = null;
	try {
		const body = { ...value.value, radius_m: Number(value.value.radius_m) || 100 };
		let id = existing.value;
		if (id) await patch(`/settings/locations/${id}`, body);
		else id = (await post<{ id: number }>('/settings/locations', body)).id;
		existing.value = id;
		await ensureOwnEmployee(id);
		await session.refresh();
		emit('done');
	} catch (err) {
		error.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
	} finally {
		busy.value = false;
	}
}
</script>
