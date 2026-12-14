<!-- Round avatar: photo when there is one, otherwise initials. -->
<template>
	<FAvatar :label="initials(name)" :image="src ?? undefined" :size="size" shape="circle" />
</template>

<script setup lang="ts">
import { Avatar as FAvatar } from 'frappe-ui';
import { initials } from '#lib/session.js';

withDefaults(defineProps<{ name: string; src?: string | null; size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl' }>(), { size: 'md' });
</script>
