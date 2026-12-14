<!-- 08.1 Business profile: name, logo, time zone, app address (read-only). -->
<template>
	<SettingsTitle :title="t('settings.nav.business')" :subtitle="t('settings.business.subtitle')">
		<Button variant="solid" type="submit" form="biz-form" :disabled="!biz || saving" :label="t('common.save')">
			<template #prefix><Icon name="check" /></template>
		</Button>
	</SettingsTitle>

	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!biz" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<form v-else id="biz-form" class="flex flex-col" @submit.prevent="save">
		<SettingsRow for="biz-name" :title="t('settings.business.name')">
			<TextInput id="biz-name" v-model="name" class="w-full md:w-72" required maxlength="100" :error="error?.field === 'name' ? tError(error.code) : undefined" />
		</SettingsRow>
		<SettingsRow :title="t('settings.business.logo')">
			<LogoField class="w-full md:w-96" :src="biz.logo_url" :name="name" :filename="logoName" :busy="logoBusy" removable @file="setLogo" @remove="removeLogo" />
		</SettingsRow>
		<SettingsRow :title="t('settings.business.timezone')">
			<Select v-model="timezone" class="w-full md:w-72" :aria-label="t('settings.business.timezone')" :options="tzOptions" :empty-text="t('common.no_results')" />
		</SettingsRow>
		<SettingsRow for="biz-host" :title="t('settings.business.app_address')" :description="t('settings.business.app_address_hint')">
			<TextInput id="biz-host" class="w-full md:w-72" :model-value="host" readonly>
				<template #prefix><Icon name="lock" :size="14" class="text-ink-gray-5" /></template>
			</TextInput>
		</SettingsRow>
		<ErrorMessage v-if="error && error.field !== 'name'" class="mt-3" role="alert" :message="tError(error.code)" />
	</form>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { ApiError, del, get, patch, upload } from '#lib/api/client.js';
import { Icon, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import LogoField from '#lib/settings/LogoField.vue';
import SettingsRow from '#lib/settings/SettingsRow.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import { TIMEZONES, tzLabelKey } from '#lib/settings/logic.js';
import type { BusinessSettings } from '#lib/settings/types.js';

const biz = ref<BusinessSettings | null>(null);
const name = ref('');
const timezone = ref<string | number | null>('Asia/Jakarta');
const loadError = ref<string | null>(null);
const error = ref<{ code: string; field?: string } | null>(null);
const saving = ref(false);
const logoBusy = ref(false);
const logoName = ref<string | null>(null);
const host = location.host;
const tzOptions = TIMEZONES.map((tz) => ({ label: t(tzLabelKey(tz)), value: tz }));

async function load() {
	loadError.value = null;
	try {
		biz.value = await get<BusinessSettings>('/settings/business');
		name.value = biz.value.name;
		timezone.value = biz.value.timezone;
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

async function save() {
	saving.value = true;
	error.value = null;
	try {
		biz.value = await patch<BusinessSettings>('/settings/business', { name: name.value, timezone: timezone.value });
		await session.refresh();
		toast.show(t('common.saved'));
	} catch (err) {
		error.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
	} finally {
		saving.value = false;
	}
}

async function logo(call: () => Promise<BusinessSettings>, filename: string | null) {
	logoBusy.value = true;
	try {
		biz.value = await call();
		logoName.value = filename;
		await session.refresh();
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	} finally {
		logoBusy.value = false;
	}
}
const setLogo = (file: File) => logo(() => upload<BusinessSettings>('/settings/business/logo', { file }), file.name);
const removeLogo = () => logo(() => del<BusinessSettings>('/settings/business/logo'), null);
</script>
