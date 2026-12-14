<!--
  Laptop sidebar for admins and employees (Frappe CRM style). The header (business
  and person) opens the account menu; then search (admins), notifications, the menus,
  and the setup progress card while setup is unfinished.
-->
<template>
	<Sidebar :aria-label="t('nav.main')" :collapsible="false" class="flex flex-col">
		<div class="p-2">
			<AccountMenu side="bottom">
				<button type="button" class="flex w-full items-center gap-2 rounded-lg px-1.5 py-1.5 text-left hover:bg-surface-gray-3" :aria-label="t('sidebar.account_menu')" aria-haspopup="menu">
					<img v-if="info.business.logo_url" :src="info.business.logo_url" alt="" class="size-8 flex-none rounded-lg object-cover" />
					<span v-else class="grid size-8 flex-none place-items-center rounded-lg bg-surface-gray-9 text-sm-semibold text-ink-gray-1" aria-hidden="true">{{ initials(info.business.name) }}</span>
					<span class="flex min-w-0 flex-1 flex-col">
						<span class="truncate text-base-medium text-ink-gray-9">{{ info.business.name }}</span>
						<span class="truncate text-xs text-ink-gray-5">{{ info.user.name }}</span>
					</span>
					<Icon name="chevronDown" :size="14" class="text-ink-gray-5" />
				</button>
			</AccountMenu>
		</div>
		<div class="flex flex-col gap-0.5 px-2 pb-2">
			<SidebarItem v-if="search" :label="t('sidebar.search_placeholder')" :icon="icons.search" @click="searchOpen = true">
				<template #suffix><kbd class="pe-1.5 text-xs text-ink-gray-4">⌘K</kbd></template>
			</SidebarItem>
			<NotificationBell side="right">
				<SidebarItem :label="t('notif.title')" :icon="icons.bell">
					<template v-if="notifications.unread" #suffix><Badge theme="red" variant="solid" :label="notifications.unread" /></template>
				</SidebarItem>
			</NotificationBell>
		</div>
		<div class="flex-1 overflow-y-auto border-t border-outline-gray-1 px-2 py-2">
			<SidebarItem v-for="item in items" :key="item.key" :label="t(item.label)" :icon="icons[item.icon]" :route="item.href" :active="isActive(item.href, route.path, item.exact)">
				<template v-if="item.count" #suffix><Badge theme="gray" :label="item.count" /></template>
			</SidebarItem>
		</div>
		<RouterLink v-if="setup" :to="setup.href" class="mx-2 mb-2 flex flex-col gap-1.5 rounded-lg border border-outline-gray-2 bg-surface-base p-2.5 hover:bg-surface-gray-1">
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
	</Sidebar>
	<EmployeeSearch v-if="search" v-model:open="searchOpen" />
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { RouterLink, useRoute } from 'vue-router';
import { Badge, Progress, Sidebar, SidebarItem } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { icons } from '#lib/components/icons.js';
import { isActive, type NavItem } from '#lib/components/nav.js';
import { t } from '#lib/i18n/index.js';
import { initials, session } from '#lib/session.js';
import AccountMenu from './AccountMenu.vue';
import EmployeeSearch from './EmployeeSearch.vue';
import NotificationBell from './NotificationBell.vue';
import { notifications } from './notifications.js';

const props = withDefaults(defineProps<{ items: NavItem[]; search?: boolean; showSetup?: boolean }>(), { search: false, showSetup: false });
const route = useRoute();
const searchOpen = ref(false);
const info = computed(() => session.info!);
const STEP_NUMBER: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };
const setup = computed(() => {
	const s = info.value.setup;
	if (!props.showSetup || s.complete) return undefined;
	const todo = s.steps.filter((x) => x.state === 'todo');
	const first = todo[0]?.key;
	return {
		done: s.done,
		total: s.total,
		next: todo.map((x) => t(`setup.step_${x.key}`)).join(' & '),
		href: first ? `/setup?step=${STEP_NUMBER[first] ?? 3}` : '/setup'
	};
});
</script>
