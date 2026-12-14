<!-- 08.4 Work hours per weekday (reference for lateness when there is no shift). -->
<template>
	<SettingsTitle :title="t('settings.nav.hours')" :subtitle="t('settings.hours.subtitle')">
		<Button variant="solid" :disabled="!days || saving" :label="t('common.save')" @click="save">
			<template #prefix><Icon name="check" /></template>
		</Button>
	</SettingsTitle>

	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!days" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<template v-else>
		<WorkHoursTable v-model:days="days" />
		<ErrorMessage v-if="error" role="alert" :message="tError(error)" />
		<Note class="max-w-2xl">{{ t('settings.hours.note') }}</Note>
	</template>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Button, ErrorMessage } from 'frappe-ui';
import { ApiError, get, put } from '#lib/api/client.js';
import { Icon, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import Note from '#lib/settings/Note.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import WorkHoursTable from '#lib/settings/WorkHoursTable.vue';
import type { WorkDay } from '#lib/settings/types.js';

const days = ref<WorkDay[] | null>(null);
const loadError = ref<string | null>(null);
const error = ref<string | null>(null);
const saving = ref(false);

async function load() {
	loadError.value = null;
	try {
		days.value = await get<WorkDay[]>('/work-hours');
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

async function save() {
	if (!days.value) return;
	saving.value = true;
	error.value = null;
	try {
		days.value = await put<WorkDay[]>('/settings/work-hours', days.value);
		await session.refresh();
		toast.show(t('common.saved'));
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		saving.value = false;
	}
}
</script>
