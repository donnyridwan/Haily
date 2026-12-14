<!-- Phones only allow the camera and GPS over HTTPS (localhost is exempt). -->
<template>
	<Alert v-if="insecure" class="m-3" theme="amber" :title="t('shell.http_warning')">
		<template #description>
			<a class="underline" href="https://github.com/donnyridwan/haily/blob/main/docs/install-guide.md#https" target="_blank" rel="noreferrer">{{ t('shell.http_guide') }}</a>
		</template>
	</Alert>
</template>

<script setup lang="ts">
import { Alert } from 'frappe-ui';
import { t } from '#lib/i18n/index.js';

const insecure = location.protocol === 'http:' && !['localhost', '127.0.0.1'].includes(location.hostname);
</script>
