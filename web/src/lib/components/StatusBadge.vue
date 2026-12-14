<!-- A status: always the word, the colour only helps (never colour alone). -->
<template>
	<Badge :theme="tone" :label="label" variant="subtle" size="md" />
</template>

<script setup lang="ts">
import { Badge } from 'frappe-ui';
import type { BadgeTone } from './status.js';

withDefaults(defineProps<{ tone?: BadgeTone; label: string }>(), { tone: 'gray' });
</script>
