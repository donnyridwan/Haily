<template>
	<TabButtons :aria-label="t('theme.label')" :options="options" :model-value="theme.preference" @update:model-value="(v) => theme.set(v as ThemePreference)" />
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { TabButtons } from 'frappe-ui';
import { t } from '#lib/i18n/index.js';
import { theme, type ThemePreference } from '#lib/theme/theme.js';
import { icons } from './icons.js';

const options = computed(() => [
	{ value: 'light', label: t('theme.light'), iconLeft: icons.sun },
	{ value: 'dark', label: t('theme.dark'), iconLeft: icons.moon },
	{ value: 'system', label: t('theme.system'), iconLeft: icons.monitor }
]);
</script>
