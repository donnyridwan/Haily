<!-- Segmented choice inside forms ("Segmen"): a label over equal-width buttons. -->
<template>
	<div class="flex flex-col gap-1.5">
		<FormLabel :id="id" :label="label" />
		<TabButtons :aria-labelledby="id" :options="options" :model-value="value" fluid @update:model-value="(v) => (value = v as T)" />
	</div>
</template>

<script setup lang="ts" generic="T extends string | number">
import { useId } from 'vue';
import { FormLabel, TabButtons } from 'frappe-ui';

const value = defineModel<T>({ required: true });
defineProps<{ label: string; options: { value: T; label: string }[] }>();
const id = useId();
</script>
