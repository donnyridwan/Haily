<!-- One setting: title + description on the left, its control (default slot) on the right. -->
<template>
	<div class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-outline-gray-1 px-4 py-3.5 last:border-b-0">
		<div class="flex min-w-0 flex-1 basis-56 flex-col gap-0.5">
			<label v-if="for" :for="for" class="text-base-medium text-ink-gray-8">{{ title }}</label>
			<span v-else class="text-base-medium text-ink-gray-8">{{ title }}</span>
			<span v-if="description" class="text-p-sm text-ink-gray-5">{{ description }}</span>
			<slot name="below" />
		</div>
		<slot />
	</div>
</template>

<script setup lang="ts">
defineProps<{ title: string; description?: string; for?: string }>();
</script>
