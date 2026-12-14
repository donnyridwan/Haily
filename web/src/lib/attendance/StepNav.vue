<!--
  Previous / label / next stepper used for days, months and weeks. The label
  opens the native date (or month) picker.
-->
<template>
	<div class="flex items-center gap-1 max-md:flex-1">
		<Button :aria-label="prevLabel" @click="emit('prev')">
			<template #icon><Icon name="chevronLeft" /></template>
		</Button>
		<span class="relative flex flex-1">
			<Button class="w-full" :aria-label="`${t('attendance.nav.pick_date')}: ${label}`" :label="label" @click="open">
				<template #prefix><Icon name="calendar" :size="14" /></template>
			</Button>
			<input
				ref="input"
				class="pointer-events-none absolute inset-x-0 bottom-0 h-px w-full border-0 p-0 opacity-0"
				:type="pick"
				:value="value"
				tabindex="-1"
				aria-hidden="true"
				@change="(e) => (e.target as HTMLInputElement).value && emit('pick', (e.target as HTMLInputElement).value)"
			/>
		</span>
		<Button :aria-label="nextLabel" :disabled="nextDisabled" @click="emit('next')">
			<template #icon><Icon name="chevronRight" /></template>
		</Button>
	</div>
</template>

<script setup lang="ts">
import { useTemplateRef } from 'vue';
import { Button } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';

const props = defineProps<{ label: string; prevLabel: string; nextLabel: string; pick: 'date' | 'month'; value?: string; nextDisabled?: boolean }>();
const emit = defineEmits<{ prev: []; next: []; pick: [value: string] }>();

const input = useTemplateRef<HTMLInputElement>('input');
function open() {
	try {
		input.value?.showPicker();
	} catch {
		input.value?.focus();
	}
}
</script>
