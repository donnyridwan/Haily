<!-- Number input with a unit right after the value ("10 menit"). -->
<template>
	<TextInput
		:id="id"
		type="number"
		inputmode="numeric"
		:min="min"
		:max="max"
		:step="step"
		:aria-label="label"
		:aria-invalid="invalid || undefined"
		:style="width ? { width: `${width}px` } : undefined"
		:model-value="value"
		@update:model-value="(v) => (value = Number(v))"
		@change="emit('change', value)"
	>
		<template #suffix><span class="text-base text-ink-gray-5">{{ unit }}</span></template>
	</TextInput>
</template>

<script setup lang="ts">
import { TextInput } from 'frappe-ui';

const value = defineModel<number>({ default: 0 });
withDefaults(
	defineProps<{
		unit: string;
		min?: number;
		max?: number;
		step?: number;
		width?: number;
		id?: string;
		/** Accessible name when there is no <label for>. */
		label?: string;
		invalid?: boolean;
	}>(),
	{ step: 1 }
);
const emit = defineEmits<{ change: [value: number] }>();
</script>
