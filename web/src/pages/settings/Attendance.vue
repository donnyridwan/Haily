<!-- 08.5 Attendance rules: selfie, location check, grace period, GPS accuracy, photo retention. -->
<template>
	<SettingsTitle :title="t('settings.nav.attendance')" :subtitle="t('settings.attendance.subtitle')">
		<Button variant="solid" :disabled="!rules || saving" :label="t('common.save')" @click="save">
			<template #prefix><Icon name="check" /></template>
		</Button>
	</SettingsTitle>

	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!rules" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<template v-else>
		<SettingsCard>
			<SettingsRow :title="t('settings.attendance.selfie')" :description="t('settings.attendance.selfie_text')">
				<Toggle v-model:checked="rules.require_selfie" :label="t('settings.attendance.selfie')" />
			</SettingsRow>
			<SettingsRow :title="t('settings.attendance.location_check')" :description="t('settings.attendance.location_check_text')">
				<Toggle v-model:checked="rules.validate_location" :label="t('settings.attendance.location_check')" />
			</SettingsRow>
			<SettingsRow for="r-grace" :title="t('settings.attendance.grace')" :description="t('settings.attendance.grace_text')">
				<template #below><ErrorMessage v-if="error?.field === 'grace_minutes'" :message="tError(error.code)" /></template>
				<NumberUnit id="r-grace" v-model="rules.grace_minutes" :unit="t('settings.attendance.minutes')" :min="0" :max="240" :width="130" :invalid="error?.field === 'grace_minutes'" />
			</SettingsRow>
			<SettingsRow for="r-gps" :title="t('settings.attendance.gps')" :description="t('settings.attendance.gps_text')">
				<template #below><ErrorMessage v-if="error?.field === 'gps_accuracy_m'" :message="tError(error.code)" /></template>
				<NumberUnit id="r-gps" v-model="rules.gps_accuracy_m" :unit="t('settings.attendance.meters')" :min="10" :max="5000" :width="130" :invalid="error?.field === 'gps_accuracy_m'" />
			</SettingsRow>
		</SettingsCard>

		<SettingsCard icon="camera" :title="t('settings.attendance.photos_title')">
			<RadioGroup v-model="rules.photo_retention_days" class="px-4 py-3.5" :aria-label="t('settings.attendance.photos_title')">
				<Radio v-for="r in RETENTION" :key="r.days" :value="r.days" :label="t(r.label)" :description="t(r.hint)" />
			</RadioGroup>
			<div class="mx-4 flex flex-wrap items-center gap-3 border-t border-outline-gray-1 pb-3.5 pt-3">
				<span class="min-w-0 flex-1 basis-60 text-p-sm text-ink-gray-5">{{ photos ? t('settings.backup.photos_usage', { n: photos.files, size: formatBytes(photos.bytes, i18n.locale) }) : t('settings.attendance.photos_note') }}</span>
				<PurgePhotos />
			</div>
		</SettingsCard>
		<ErrorMessage v-if="error && !['grace_minutes', 'gps_accuracy_m'].includes(error.field ?? '')" role="alert" :message="tError(error.code)" />
	</template>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Button, ErrorMessage, Radio, RadioGroup } from 'frappe-ui';
import { ApiError, get, patch } from '#lib/api/client.js';
import { Icon, toast } from '#lib/components/index.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import NumberUnit from '#lib/settings/NumberUnit.vue';
import PurgePhotos from '#lib/settings/PurgePhotos.vue';
import SettingsCard from '#lib/settings/SettingsCard.vue';
import SettingsRow from '#lib/settings/SettingsRow.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import Toggle from '#lib/settings/Toggle.vue';
import { formatBytes } from '#lib/settings/logic.js';
import type { BusinessSettings } from '#lib/settings/types.js';

type Rules = Pick<BusinessSettings, 'require_selfie' | 'validate_location' | 'grace_minutes' | 'gps_accuracy_m' | 'photo_retention_days'>;
const rules = ref<Rules | null>(null);
const photos = ref<{ files: number; bytes: number } | null>(null);
const loadError = ref<string | null>(null);
const error = ref<{ code: string; field?: string } | null>(null);
const saving = ref(false);

const RETENTION = [
	{ days: 30, label: 'settings.attendance.keep_30', hint: 'settings.attendance.keep_30_hint' },
	{ days: 90, label: 'settings.attendance.keep_90', hint: 'settings.attendance.keep_90_hint' },
	{ days: 0, label: 'settings.attendance.keep_never', hint: 'settings.attendance.keep_never_hint' }
];

function pick(b: BusinessSettings): Rules {
	const { require_selfie, validate_location, grace_minutes, gps_accuracy_m, photo_retention_days } = b;
	return { require_selfie, validate_location, grace_minutes, gps_accuracy_m, photo_retention_days };
}
async function load() {
	loadError.value = null;
	try {
		rules.value = pick(await get<BusinessSettings>('/settings/business'));
		// Figma 08.5 shows how much the photos take; the backups list already reports it.
		get<{ photos: { files: number; bytes: number } }>('/settings/backups').then((r) => (photos.value = r.photos), () => {});
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

async function save() {
	if (!rules.value) return;
	saving.value = true;
	error.value = null;
	try {
		const body = { ...rules.value, grace_minutes: Number(rules.value.grace_minutes) || 0, gps_accuracy_m: Number(rules.value.gps_accuracy_m) || 0 };
		rules.value = pick(await patch<BusinessSettings>('/settings/business', body));
		await session.refresh();
		toast.show(t('common.saved'));
	} catch (err) {
		error.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
	} finally {
		saving.value = false;
	}
}
</script>
