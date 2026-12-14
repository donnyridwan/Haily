<!--
  Settings shell (Figma 08) in the style of frappe-ui's SettingsDialog, as pages: a slim
  grouped section menu on the left (laptop), the section on the right in a medium Page.
  On phone the menu is the /settings page itself and sections get a back link.
-->
<template>
	<PageHeader :title="viewport.phone && section ? t(section.label) : t('settings.title')" :back="viewport.phone ? (section ? '/settings' : '/more') : undefined" />
	<div class="flex md:min-h-[calc(100dvh-3rem)]">
		<nav class="sticky top-0 flex w-[220px] flex-none flex-col gap-4 self-start border-r border-outline-gray-1 p-2 max-md:hidden md:min-h-[calc(100dvh-3rem)]" :aria-label="t('settings.menu')">
			<SettingsNavGroup v-for="g in settingsGroups" :key="g.label" :label="t(g.label)">
				<RouterLink
					v-for="s in g.sections"
					:key="s.key"
					:to="s.href"
					:aria-current="section?.key === s.key ? 'page' : undefined"
					:class="['flex h-7 items-center gap-2 rounded px-2 text-base', section?.key === s.key ? 'bg-surface-gray-3 text-ink-gray-9' : 'text-ink-gray-7 hover:bg-surface-gray-2']"
				>
					<Icon :name="s.icon" :size="16" class="flex-none text-ink-gray-6" />
					<span class="min-w-0 flex-1 truncate">{{ t(s.label) }}</span>
				</RouterLink>
			</SettingsNavGroup>
		</nav>
		<Page v-if="section" size="medium" class="min-w-0"><RouterView /></Page>
		<div v-else class="min-w-0 flex-1"><RouterView /></div>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { RouterLink, RouterView, useRoute } from 'vue-router';
import { SettingsNavGroup } from 'frappe-ui';
import { Icon, isActive } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { settingsGroups, settingsSections } from '#lib/settings/sections.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const route = useRoute();
const section = computed(() => settingsSections.find((s) => isActive(s.href, route.path)));
</script>
