<!-- Setup 1 · business: name, logo (uploaded after the account exists), time zone. -->
<template>
	<form id="step-form" class="flex flex-col gap-4" @submit.prevent="emit('next')">
		<TextInput v-model="draft.name" size="md" :label="t('setup.business_name')" required maxlength="100" autocomplete="organization" autofocus />
		<div class="flex flex-col gap-1.5">
			<span class="text-sm text-ink-gray-6">{{ t('setup.logo') }} <span class="text-ink-gray-4">{{ t('common.optional') }}</span></span>
			<LogoField dashed removable :src="draft.logoUrl" :name="draft.name" :filename="draft.logo?.name" @file="setLogo" @remove="removeLogo" />
		</div>
		<Select
			v-model="draft.timezone"
			size="md"
			:label="t('setup.timezone')"
			:description="t('setup.timezone_help')"
			:options="TIMEZONES.map((tz) => ({ label: t(tzLabelKey(tz)), value: tz }))"
			:empty-text="t('common.no_results')"
		/>
	</form>
</template>

<script setup lang="ts">
import { Select, TextInput } from 'frappe-ui';
import { t } from '#lib/i18n/index.js';
import LogoField from '#lib/settings/LogoField.vue';
import { TIMEZONES, tzLabelKey } from '#lib/settings/logic.js';
import type { BusinessDraft } from './types.js';

const draft = defineModel<BusinessDraft>('draft', { required: true });
const emit = defineEmits<{ next: [] }>();

function setLogo(file: File) {
	if (draft.value.logoUrl) URL.revokeObjectURL(draft.value.logoUrl);
	draft.value.logo = file;
	draft.value.logoUrl = URL.createObjectURL(file);
}
function removeLogo() {
	if (draft.value.logoUrl) URL.revokeObjectURL(draft.value.logoUrl);
	draft.value.logo = null;
	draft.value.logoUrl = null;
}
</script>
