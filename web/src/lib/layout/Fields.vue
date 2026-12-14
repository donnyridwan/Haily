<!-- Label / value rows (record details). A value may be empty: it shows "–". -->
<template>
	<dl class="grid grid-cols-[minmax(110px,40%)_1fr] gap-x-3 gap-y-2.5 text-base">
		<template v-for="f in items" :key="f.label">
			<dt class="text-ink-gray-5">{{ f.label }}</dt>
			<dd class="min-w-0 break-words text-ink-gray-8">{{ f.value === null || f.value === undefined || f.value === '' ? '–' : f.value }}</dd>
		</template>
	</dl>
</template>

<script setup lang="ts">
defineProps<{ items: { label: string; value?: string | number | null }[] }>();
</script>
