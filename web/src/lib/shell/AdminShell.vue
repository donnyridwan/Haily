<!--
  Admin frame. Laptop: sidebar (menus, employee search, setup progress, account).
  Phone: bottom tabs; the rest of the menus live on /more.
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
		<template #sidebar>
			<Sidebar :aria-label="t('nav.main')" :collapsible="false" class="flex flex-col">
				<SidebarHeader :title="info.business.name" :logo="info.business.logo_url ?? undefined" />
				<div class="px-2 pb-2">
					<Button class="w-full !justify-start" variant="subtle" @click="searchOpen = true">
						<template #prefix><Icon name="search" :size="14" /></template>
						<span class="flex-1 text-left text-ink-gray-5">{{ t('sidebar.search_placeholder') }}</span>
						<template #suffix><kbd class="text-xs text-ink-gray-4">⌘K</kbd></template>
					</Button>
				</div>
				<div class="flex-1 overflow-y-auto px-2">
					<SidebarItem v-for="item in adminNav" :key="item.key" :label="t(item.label)" :icon="icons[item.icon]" :route="item.href" :active="isActive(item.href, route.path, item.exact)">
						<template v-if="item.key === 'requests' && counts.pending" #suffix>
							<Badge theme="red" variant="solid" :label="counts.pending" />
						</template>
					</SidebarItem>
				</div>
				<RouterLink v-if="setup" :to="setup.href" class="mx-2 mb-2 flex flex-col gap-1.5 rounded-lg border border-outline-gray-2 p-2.5 hover:bg-surface-gray-2">
					<span class="flex items-center gap-2 text-sm">
						<Icon name="building" :size="12" />
						<span class="flex-1 text-ink-gray-8">{{ t('sidebar.setup_title') }}</span>
						<span class="text-ink-gray-5" :aria-label="t('sidebar.setup_progress', { done: setup.done, total: setup.total })">{{ setup.done }}/{{ setup.total }}</span>
					</span>
					<Progress :value="(setup.done / setup.total) * 100" size="sm" />
					<span class="flex items-center gap-1 text-xs text-ink-gray-5">
						<span class="min-w-0 flex-1 truncate">{{ setup.next }}</span>
						<span class="text-ink-gray-7">{{ t('sidebar.setup_continue') }}</span>
						<Icon name="chevronRight" :size="12" />
					</span>
				</RouterLink>
				<div class="border-t border-outline-gray-1 p-2">
					<AccountMenu side="top">
						<button type="button" class="flex w-full items-center gap-2 rounded px-1.5 py-1.5 text-left hover:bg-surface-gray-2" :aria-label="t('sidebar.account_menu')" aria-haspopup="menu">
							<Avatar :name="info.user.name" size="md" />
							<span class="flex min-w-0 flex-1 flex-col">
								<span class="truncate text-base-medium text-ink-gray-8">{{ info.user.name }}</span>
								<span class="text-xs text-ink-gray-5">{{ t('sidebar.manage_business') }}</span>
							</span>
							<Icon name="updown" :size="14" class="text-ink-gray-5" />
						</button>
					</AccountMenu>
				</div>
			</Sidebar>
		</template>
		<HttpWarning />
		<slot />
	</DesktopShell>
	<EmployeeSearch v-model:open="searchOpen" />
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { RouterLink, useRoute } from 'vue-router';
import { Badge, Button, DesktopShell, MobileNav, MobileNavItem, MobileShell, Progress, Sidebar, SidebarHeader, SidebarItem } from 'frappe-ui';
import Avatar from '#lib/components/Avatar.vue';
import Icon from '#lib/components/Icon.vue';
import { icons } from '#lib/components/icons.js';
import { adminNav, adminTabs, isActive } from '#lib/components/nav.js';
import { t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { viewport } from '#lib/viewport.js';
import AccountMenu from './AccountMenu.vue';
import EmployeeSearch from './EmployeeSearch.vue';
import HttpWarning from './HttpWarning.vue';
import { counts } from './counts.js';

const route = useRoute();
const searchOpen = ref(false);
const info = computed(() => session.info!);
const STEP_NUMBER: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };
const setup = computed(() => {
	const s = info.value.setup;
	if (s.complete) return undefined;
	const todo = s.steps.filter((x) => x.state === 'todo');
	const first = todo[0]?.key;
	return {
		done: s.done,
		total: s.total,
		next: todo.map((x) => t(`setup.step_${x.key}`)).join(' & '),
		href: first ? `/setup?step=${STEP_NUMBER[first] ?? 3}` : '/setup'
	};
});

let timer: ReturnType<typeof setInterval> | undefined;
onMounted(() => {
	counts.load();
	timer = setInterval(() => counts.load(), 60_000);
});
onBeforeUnmount(() => clearInterval(timer));
</script>
