<!--
  Employee app: phone layout with bottom tabs. On a laptop it is a centred
  phone-width column (the transform makes the shell's fixed frame stay inside it).
-->
<template>
	<div class="mx-auto h-dvh max-w-[480px] [transform:translateZ(0)] md:border-x md:border-outline-gray-2">
		<MobileShell>
			<slot />
			<template v-if="!bare" #nav>
				<MobileNav>
					<MobileNavItem v-for="item in employeeTabs" :key="item.key" :label="t(item.label)" :icon="icons[item.icon]" :route="item.href" :active="isActive(item.href, route.path, item.exact)" />
				</MobileNav>
			</template>
		</MobileShell>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import { MobileNav, MobileNavItem, MobileShell } from 'frappe-ui';
import { icons } from '#lib/components/icons.js';
import { employeeTabs, isActive } from '#lib/components/nav.js';
import { t } from '#lib/i18n/index.js';

const route = useRoute();
/** Sub-pages (details, forms) and the camera hide the tab bar; they have a back arrow. */
const bare = computed(() => /^\/me\/(clock|[^/]+\/.+)/.test(route.path));
</script>
