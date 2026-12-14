<!-- Quiet info note under a settings section (text or richer content in the default slot). -->
<template>
	<div class="flex items-start gap-2 rounded-lg bg-surface-gray-2 px-3 py-2.5 text-p-sm text-ink-gray-7">
		<Icon name="info" class="mt-0.5 text-ink-gray-5" />
		<div class="min-w-0 flex-1"><slot /></div>
	</div>
</template>

<script setup lang="ts">
import Icon from '#lib/components/Icon.vue';
</script>
