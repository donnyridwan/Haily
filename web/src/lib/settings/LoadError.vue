<!-- Error while loading a screen, with a retry button. -->
<template>
	<Alert theme="red" :title="tError(code)" role="alert">
		<template #actions><Button :label="t('common.retry')" @click="emit('retry')" /></template>
	</Alert>
</template>

<script setup lang="ts">
import { Alert, Button } from 'frappe-ui';
import { t, tError } from '#lib/i18n/index.js';

defineProps<{ code: string }>();
const emit = defineEmits<{ retry: [] }>();
</script>
