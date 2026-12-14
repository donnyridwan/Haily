<!--
  Content area of a page that is not a list or a record: forms, dashboards, settings
  sections, the employee screens. Keeps lines readable on wide screens.
  size: narrow (forms, employee screens) · medium (detail text, settings) · wide (dashboards).
-->
<template>
	<div :class="['mx-auto flex w-full flex-col gap-5 px-4 py-4 md:px-6 md:py-6', WIDTH[size]]"><slot /></div>
</template>

<script setup lang="ts">
const WIDTH = { narrow: 'max-w-2xl', medium: 'max-w-4xl', wide: 'max-w-6xl' } as const;
withDefaults(defineProps<{ size?: keyof typeof WIDTH }>(), { size: 'medium' });
</script>
