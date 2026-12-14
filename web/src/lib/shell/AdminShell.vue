<!--
  Admin frame. Laptop: sidebar (AppSidebar). Phone: bottom tabs; the other menus
  live on /more.
-->
<template>
	<MobileShell v-if="viewport.phone">
		<HttpWarning />
		<slot />
		<template #nav>
			<MobileNav>
				<MobileNavItem v-for="item in adminTabs" :key="item.key" :label="t(item.label)" :icon="icons[item.icon]" :route="item.href" :active="isActive(item.href, route.path, item.exact)" />
			</MobileNav>
		</template>
	</MobileShell>
	<DesktopShell v-else>
		<template #sidebar><AppSidebar :items="items" search show-setup /></template>
		<HttpWarning />
		<slot />
	</DesktopShell>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from 'vue';
import { useRoute } from 'vue-router';
import { DesktopShell, MobileNav, MobileNavItem, MobileShell } from 'frappe-ui';
import { icons } from '#lib/components/icons.js';
import { adminNav, adminTabs, isActive } from '#lib/components/nav.js';
import { t } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';
import AppSidebar from './AppSidebar.vue';
import HttpWarning from './HttpWarning.vue';
import { counts } from './counts.js';

const route = useRoute();
const items = computed(() => adminNav.map((i) => (i.key === 'requests' && counts.pending ? { ...i, count: counts.pending } : i)));

let timer: ReturnType<typeof setInterval> | undefined;
onMounted(() => {
	counts.load();
	timer = setInterval(() => counts.load(), 60_000);
});
onBeforeUnmount(() => clearInterval(timer));
</script>
