<!-- Admin "More" (phone): account, the menus that are not bottom tabs, view switch, language, theme, sign out. -->
<template>
	<PageHeader :title="t('more.title')" :bell="false" />
	<div v-if="user" class="flex w-full max-w-xl flex-1 flex-col gap-3 p-4 md:p-6">
		<div class="flex items-center gap-3 rounded-lg border border-outline-gray-2 bg-surface-base p-3">
			<Avatar :name="user.name" size="xl" />
			<span class="flex min-w-0 flex-1 flex-col">
				<span class="truncate text-base-medium text-ink-gray-8">{{ user.name }}</span>
				<span class="truncate text-sm text-ink-gray-5">{{ t('more.role_line', { business: session.info?.business.name ?? '' }) }}</span>
			</span>
		</div>

		<ul class="divide-y divide-outline-gray-1 overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-base">
			<li v-for="item in items" :key="item.key">
				<RouterLink :to="item.href" class="flex min-h-13 items-center gap-3 px-3.5 hover:bg-surface-gray-1">
					<Icon :name="item.icon" class="flex-none text-ink-gray-5" />
					<span class="min-w-0 flex-1 truncate text-base text-ink-gray-8">{{ t(item.label) }}</span>
					<span v-if="meta[item.key]" class="truncate text-sm text-ink-gray-5">{{ meta[item.key] }}</span>
					<Icon name="chevronRight" class="flex-none text-ink-gray-4" />
				</RouterLink>
			</li>
		</ul>

		<div v-if="user.is_admin && user.employee_id" class="flex flex-col gap-2">
			<span class="text-sm font-medium text-ink-gray-5">{{ t('more.view') }}</span>
			<TabButtons fluid :aria-label="t('more.view')" :options="modes" :model-value="session.mode" @update:model-value="(v) => switchMode(v as 'business' | 'personal')" />
			<span class="text-p-sm text-ink-gray-5">{{ t('more.mine_help') }}</span>
		</div>

		<ul class="divide-y divide-outline-gray-1 rounded-lg border border-outline-gray-2 bg-surface-base">
			<li class="flex min-h-13 items-center gap-3 px-3.5">
				<Icon name="globe" class="flex-none text-ink-gray-5" />
				<span class="flex-1 text-base text-ink-gray-8">{{ t('language.label') }}</span>
				<TabButtons :aria-label="t('language.label')" :options="LANGS" :model-value="i18n.locale" @update:model-value="(v) => setLocale(v as Locale)" />
			</li>
			<li class="flex min-h-13 items-center gap-3 px-3.5">
				<Icon :name="theme.resolved === 'dark' ? 'moon' : 'sun'" class="flex-none text-ink-gray-5" />
				<span class="flex-1 text-base text-ink-gray-8">{{ t('theme.label') }}</span>
				<Select class="w-36" :aria-label="t('theme.label')" :options="themes" :model-value="theme.preference" :empty-text="t('common.no_results')" @update:model-value="(v) => setTheme(v as ThemePreference)" />
			</li>
		</ul>

		<span class="flex-1" />
		<Button size="lg" theme="red" class="w-full" :label="t('more.sign_out')" @click="logout">
			<template #prefix><Icon name="logout" /></template>
		</Button>
	</div>
</template>

<script setup lang="ts">
import { computed, reactive } from 'vue';
import { RouterLink, useRouter } from 'vue-router';
import { Button, Select, TabButtons } from 'frappe-ui';
import { get, patch } from '#lib/api/client.js';
import { adminNav, adminTabs, Avatar, Icon } from '#lib/components/index.js';
import { formatMonth } from '#lib/format.js';
import { i18n, t, type Locale } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { theme, type ThemePreference } from '#lib/theme/theme.js';

const LANGS = [
	{ value: 'id', label: 'ID' },
	{ value: 'en', label: 'EN' }
];
const router = useRouter();
const user = computed(() => session.user);
// The sidebar menus that have no bottom tab (payroll, announcements, settings).
const items = adminNav.filter((n) => !adminTabs.some((tab) => tab.key === n.key));
const meta = reactive<Record<string, string>>({});
const modes = computed(() => [
	{ value: 'business', label: t('sidebar.manage_business') },
	{ value: 'personal', label: t('sidebar.my_account') }
]);
const themes = computed(() => [
	{ value: 'light', label: t('theme.light') },
	{ value: 'dark', label: t('theme.dark') },
	{ value: 'system', label: t('theme.system') }
]);

get<{ rows: { period: { year: number; month: number; status: string } }[] }>('/payroll/periods')
	.then(({ rows }) => {
		const p = rows[0]?.period;
		if (p) meta.payroll = t('more.payroll_meta', { month: formatMonth(p.year, p.month), status: t(`status.${p.status}`) });
	})
	.catch(() => {});
get<{ rows: unknown[] }>('/announcements')
	.then(({ rows }) => (meta.announcements = t('more.announcements_meta', { n: rows.length })))
	.catch(() => {});

function switchMode(mode: 'business' | 'personal') {
	session.setMode(mode);
	router.push(mode === 'business' ? '/' : '/me');
}
async function setLocale(locale: Locale) {
	i18n.set(locale);
	await patch('/account', { locale }).catch(() => {});
}
async function setTheme(pref: ThemePreference) {
	theme.set(pref);
	await patch('/account', { theme: pref }).catch(() => {});
}
async function logout() {
	notifications.stop();
	await session.logout();
	router.push('/login');
}
</script>
