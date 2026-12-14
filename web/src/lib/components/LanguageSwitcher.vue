<template>
	<TabButtons :aria-label="t('language.label')" :options="options" :model-value="i18n.locale" @update:model-value="(v) => i18n.set(v as Locale)" />
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { TabButtons } from 'frappe-ui';
import { i18n, t, type Locale } from '#lib/i18n/index.js';

const options = computed(() => [
	{ value: 'id', label: t('language.id') },
	{ value: 'en', label: t('language.en') }
]);
</script>
