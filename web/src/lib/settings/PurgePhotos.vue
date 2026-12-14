<!-- "Delete clock-in photos now" with a confirmation (POST /settings/photos/purge). -->
<template>
	<Button theme="red" :label="t('settings.purge.button')" @click="open = true">
		<template #prefix><Icon name="trash" /></template>
	</Button>
	<Modal v-model:open="open" :title="t('settings.purge.title')" size="md">
		<p class="text-p-base text-ink-gray-7">{{ t('settings.purge.text') }}</p>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" theme="red" :disabled="busy" :label="t('settings.purge.confirm')" @click="purge">
					<template #prefix><Icon name="trash" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { Button } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';

const open = ref(false);
const busy = ref(false);

async function purge() {
	busy.value = true;
	try {
		const r = await post<{ deleted: number }>('/settings/photos/purge');
		open.value = false;
		toast.show(t('settings.purge.done', { n: r.deleted }));
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
