<!--
  Employee frame. Phone: bottom tabs (sub-pages and the camera hide them; they have
  a back arrow). Laptop: the same sidebar as admins, with the employee menus; pages
  keep a readable width themselves (Page size="narrow").
-->
<template>
	<MobileShell v-if="viewport.phone">
		<slot />
		<template v-if="!bare" #nav>
			<MobileNav>
				<MobileNavItem v-for="item in employeeTabs" :key="item.key" :label="t(item.label)" :icon="icons[item.icon]" :route="item.href" :active="isActive(item.href, route.path, item.exact)" />
			</MobileNav>
		</template>
	</MobileShell>
	<DesktopShell v-else>
		<template #sidebar><AppSidebar :items="employeeNav" /></template>
		<slot />
	</DesktopShell>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import { DesktopShell, MobileNav, MobileNavItem, MobileShell } from 'frappe-ui';
import { icons } from '#lib/components/icons.js';
import { employeeNav, employeeTabs, isActive } from '#lib/components/nav.js';
import { t } from '#lib/i18n/index.js';
import { viewport } from '#lib/viewport.js';
import AppSidebar from './AppSidebar.vue';

const route = useRoute();
const bare = computed(() => /^\/me\/(clock|[^/]+\/.+)/.test(route.path));
</script>
