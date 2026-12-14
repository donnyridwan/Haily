<!-- Demo build only: says the data is made up and switches between the admin and employee view. -->
<template>
	<div data-demo-bar class="fixed bottom-4 right-4 z-50 flex items-center gap-3 rounded-lg border border-outline-gray-2 bg-surface-elevation-2 px-3 py-2 text-sm text-ink-gray-7 shadow-lg max-md:bottom-20 max-md:left-3" role="note">
		<span><strong class="text-ink-gray-9">{{ t('demo.title') }}</strong> · {{ t('demo.hint') }}</span>
		<TabButtons :aria-label="t('demo.view')" :options="options" :model-value="role()" @update:model-value="(v) => switchRole(v as Role)" />
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { TabButtons } from 'frappe-ui';
import { t } from '#lib/i18n/index.js';
import { role, switchRole, type Role } from './mock.js';

const options = computed(() => [
	{ value: 'admin', label: t('demo.admin') },
	{ value: 'employee', label: t('demo.employee') }
]);
</script>
