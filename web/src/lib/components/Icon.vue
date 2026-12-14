<!-- A Lucide icon by app name (see icons.ts); decorative unless `label` is given. -->
<template>
	<span
		:class="['inline-block shrink-0', icons[name]]"
		:style="{ width: `${size}px`, height: `${size}px` }"
		:role="label ? 'img' : undefined"
		:aria-label="label"
		:aria-hidden="label ? undefined : 'true'"
	></span>
</template>

<script setup lang="ts">
import { icons, type IconName } from './icons.js';

withDefaults(defineProps<{ name: IconName; size?: number; label?: string }>(), { size: 16 });
</script>
