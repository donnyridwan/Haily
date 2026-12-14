<!-- "Lokasi: Semua" filter (hidden when the business has a single location). -->
<template>
	<Select
		v-if="locations.length > 1"
		class="w-48"
		:aria-label="t('common.location_filter')"
		:options="options"
		:model-value="value"
		:empty-text="t('common.no_results')"
		@update:model-value="(v) => emit('change', String(v ?? ''))"
	>
		<template #prefix><Icon name="mapPin" :size="14" /></template>
	</Select>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Select } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { t } from '#lib/i18n/index.js';
import type { Location } from './types.js';

const props = withDefaults(defineProps<{ locations: Location[]; value: string; all?: boolean }>(), { all: true });
const emit = defineEmits<{ change: [value: string] }>();
const options = computed(() => [
	...(props.all ? [{ value: '', label: `${t('common.location_filter')}: ${t('common.all')}` }] : []),
	...props.locations.map((l) => ({ value: String(l.id), label: l.name }))
]);
</script>
