<!-- Round avatar: photo when there is one, otherwise two initials on a tint picked from the name. -->
<template>
	<FAvatar :label="name" :image="src ?? undefined" :size="size" :theme="theme" shape="circle">
		<template v-if="!src" #default><span class="font-medium leading-none">{{ initials(name) }}</span></template>
	</FAvatar>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Avatar as FAvatar } from 'frappe-ui';
import { initials } from '#lib/session.js';

const props = withDefaults(defineProps<{ name: string; src?: string | null; size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl' }>(), { size: 'md' });
const TINTS = ['blue', 'green', 'violet', 'amber', 'red'] as const;
const theme = computed(() => TINTS[[...props.name].reduce((a, c) => a + c.charCodeAt(0), 0) % TINTS.length]);
</script>
