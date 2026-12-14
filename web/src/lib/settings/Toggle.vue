<!-- On/off switch. `label` is the accessible name when no visible label points at it. -->
<template>
	<Switch :model-value="checked" :aria-label="label" :disabled="disabled" @update:model-value="set" />
</template>

<script setup lang="ts">
import { Switch } from 'frappe-ui';

const checked = defineModel<boolean>('checked', { default: false });
withDefaults(defineProps<{ label: string; disabled?: boolean }>(), { disabled: false });
const emit = defineEmits<{ change: [checked: boolean] }>();
function set(v: boolean) {
	checked.value = v;
	emit('change', v);
}
</script>
