<!-- Replaces frappe-ui's own required marker (vite.config.ts), whose hidden text is English. -->
<template>
	<template v-if="required">
		<span class="select-none text-ink-red-5" aria-hidden="true">*</span>
		<span class="sr-only">({{ t('common.required') }})</span>
	</template>
</template>

<script setup lang="ts">
import { t } from '#lib/i18n/index.js';

defineProps<{ required?: boolean }>();
</script>
