<!--
  Bottom sheet (phone). With `dialogOnLaptop` it becomes a centred Modal on wide screens.
  Body in the default slot.
-->
<template>
	<Modal v-if="dialogOnLaptop && !viewport.phone" v-model:open="open" :title="title" :description="subtitle" size="md">
		<slot />
	</Modal>
	<BottomSheet v-else v-model:open="open" :title="title">
		<div class="flex flex-col gap-3 px-4 pb-6">
			<p v-if="subtitle" class="text-center text-p-sm text-ink-gray-5">{{ subtitle }}</p>
			<slot />
		</div>
	</BottomSheet>
</template>

<script setup lang="ts">
import { BottomSheet } from 'frappe-ui';
import Modal from '#lib/components/Modal.vue';
import { viewport } from '#lib/viewport.js';

const open = defineModel<boolean>('open', { default: false });
defineProps<{ title: string; subtitle?: string; dialogOnLaptop?: boolean }>();
</script>
