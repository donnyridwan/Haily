<!--
  Title row of a settings section, like frappe-ui's SettingsHeader: title + description,
  actions (default slot) on the right. On phone the page header already shows the title.
-->
<template>
	<div class="flex flex-wrap items-start gap-3">
		<div class="flex min-w-0 flex-1 basis-48 flex-col gap-1">
			<h2 class="text-xl-semibold text-ink-gray-9 max-md:sr-only">{{ title }}</h2>
			<p v-if="subtitle" class="text-p-base text-ink-gray-5">{{ subtitle }}</p>
		</div>
		<div v-if="$slots.default" class="flex items-center gap-2"><slot /></div>
	</div>
</template>

<script setup lang="ts">
defineProps<{ title: string; subtitle?: string }>();
</script>
