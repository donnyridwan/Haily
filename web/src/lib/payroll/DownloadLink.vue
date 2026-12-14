<!--
  A file download that looks like a Button. `download` + same tab so the SPA router
  lets the browser fetch the file (PDF, spreadsheet) instead of routing to it.
-->
<template>
	<Button :href="href" download target="_self" rel="" :variant="variant" :size="size" :class="{ 'w-full': full }">
		<template #prefix><Icon name="download" :size="size === 'lg' ? 18 : 15" /></template>
		<slot />
	</Button>
</template>

<script setup lang="ts">
import { Button } from 'frappe-ui';
import { Icon } from '#lib/components/index.js';

withDefaults(defineProps<{ href: string; variant?: 'solid' | 'subtle' | 'outline' | 'ghost'; size?: 'sm' | 'md' | 'lg'; full?: boolean }>(), {
	variant: 'outline',
	size: 'sm'
});
</script>
