<!--
  Dialog with a translated close button (frappe-ui's own says "Close" in English).
  Body in the default slot, buttons in #actions (receives `close`).
-->
<template>
	<Dialog v-model:open="open" :size="size" :show-close-button="false" @close="emit('close')">
		<template #title="{ close }">
			<div class="flex items-start gap-3">
				<div class="min-w-0 flex-1">
					<h3 class="text-2xl-semibold leading-6 text-ink-gray-8">{{ title }}</h3>
					<p v-if="description" class="mt-1.5 text-p-base text-ink-gray-6">{{ description }}</p>
				</div>
				<Button variant="ghost" :aria-label="t('common.close')" @click="close">
					<template #icon><Icon name="x" /></template>
				</Button>
			</div>
		</template>
		<template #default="{ close }"><slot :close="close" /></template>
		<template v-if="$slots.actions" #actions="{ close }"><slot name="actions" :close="close" /></template>
	</Dialog>
</template>

<script setup lang="ts">
import { Button, Dialog, type DialogSize } from 'frappe-ui';
import { t } from '#lib/i18n/index.js';
import Icon from './Icon.vue';

const open = defineModel<boolean>('open', { default: false });
withDefaults(defineProps<{ title: string; description?: string; size?: DialogSize }>(), { size: 'lg' });
const emit = defineEmits<{ close: [] }>();
</script>
