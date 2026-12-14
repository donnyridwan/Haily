<!-- A titled block inside a Page: heading row (title, optional description, actions) and content, no card. -->
<template>
	<section class="flex flex-col gap-3">
		<div v-if="title" class="flex items-end gap-3">
			<div class="flex min-w-0 flex-1 flex-col gap-0.5">
				<h2 class="text-lg-semibold text-ink-gray-9">{{ title }}</h2>
				<p v-if="description" class="text-p-sm text-ink-gray-5">{{ description }}</p>
			</div>
			<div v-if="$slots.actions" class="flex items-center gap-2"><slot name="actions" /></div>
		</div>
		<slot />
	</section>
</template>

<script setup lang="ts">
defineProps<{ title?: string; description?: string }>();
</script>
