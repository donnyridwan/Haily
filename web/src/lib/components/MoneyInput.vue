<!-- Whole-Rupiah input: "Rp" prefix and thousands separators; the model is an integer. -->
<template>
	<TextInput :id="id" :model-value="text" inputmode="numeric" :aria-label="label" :aria-invalid="invalid || undefined" @update:model-value="onInput">
		<template #prefix><span class="text-base text-ink-gray-5">Rp</span></template>
	</TextInput>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import { TextInput } from 'frappe-ui';
import { i18n } from '#lib/i18n/index.js';

const value = defineModel<number>({ default: 0 });
defineProps<{ id?: string; label?: string; invalid?: boolean }>();

const fmt = (n: number) => (n ? new Intl.NumberFormat(i18n.locale === 'id' ? 'id-ID' : 'en-US').format(n) : '');
const text = ref(fmt(value.value));
watch([value, () => i18n.locale], () => {
	if (Number(text.value.replace(/\D/g, '') || 0) !== value.value || text.value !== fmt(value.value)) text.value = fmt(value.value);
});

function onInput(raw: string | number) {
	const digits = String(raw ?? '').replace(/\D/g, '').slice(0, 11);
	value.value = Number(digits || 0);
	text.value = fmt(value.value);
}
</script>
