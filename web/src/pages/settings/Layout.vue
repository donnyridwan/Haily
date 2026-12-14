<!--
  Settings shell (Figma 08): sub-menu on the left (laptop), section on the right.
  On phone the sub-menu is the /settings page itself and sections get a back link.
-->
<template>
	<PageHeader :title="viewport.phone && section ? t(section.label) : t('settings.title')" :back="viewport.phone ? (section ? '/settings' : '/more') : undefined" />
	<div class="flex md:min-h-[calc(100dvh-3rem)]">
		<nav class="flex w-56 flex-none flex-col gap-0.5 border-r border-outline-gray-2 px-2 py-3 max-md:hidden" :aria-label="t('settings.menu')">
			<SidebarItem v-for="s in settingsSections" :key="s.key" :label="t(s.label)" :icon="icons[s.icon]" :route="s.href" :active="section?.key === s.key" />
		</nav>
		<div class="flex min-w-0 flex-1 flex-col gap-5 p-4 md:px-8 md:py-6"><RouterView /></div>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterView, useRoute } from 'vue-router';
import { SidebarItem } from 'frappe-ui';
import { icons, isActive } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { settingsSections } from '#lib/settings/sections.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const route = useRoute();
const section = computed(() => settingsSections.find((s) => isActive(s.href, route.path)));
</script>
