<template>
	<FrappeUIProvider>
		<div v-if="!session.loaded || pending" class="grid min-h-dvh place-items-center" aria-busy="true">
			<span class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</span>
		</div>
		<RouterView v-else-if="isPublic(route.path) || !session.user" />
		<EmployeeShell v-else-if="isEmployeeArea(route.path)"><RouterView /></EmployeeShell>
		<AdminShell v-else><RouterView /></AdminShell>
		<a v-if="app.apkUpdate" :href="app.apkUpdate" class="fixed inset-x-0 top-0 z-50 bg-surface-amber-2 px-4 py-2.5 text-center text-base-medium text-ink-amber-8">{{ t('connect.apk_outdated') }}</a>
		<DemoBar v-if="DEMO" />
	</FrappeUIProvider>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, ref, watch, watchEffect } from 'vue';
import { RouterView, useRoute, useRouter } from 'vue-router';
import { FrappeUIProvider, dayjs } from 'frappe-ui';
import 'dayjs/locale/id';
import { app, isApp } from '#lib/app/native.js';
import { isEmployeeArea, isPublic, redirectFor } from '#lib/guard.js';
import { i18n, t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import EmployeeShell from '#lib/shell/EmployeeShell.vue';
import { notifications } from '#lib/shell/notifications.js';
import { theme } from '#lib/theme/theme.js';

// Employees never load the admin frame (sidebar, menus): it is fetched on demand.
const AdminShell = defineAsyncComponent(() => import('#lib/shell/AdminShell.vue'));
const DEMO = __HAILY_DEMO__;
const DemoBar = DEMO ? defineAsyncComponent(() => import('#lib/demo/DemoBar.vue')) : null;

const route = useRoute();
const router = useRouter();
// Until the router has read the URL, `route` is `/`: judging it would send deep links home.
const routerReady = ref(false);
router.isReady().then(() => (routerReady.value = true));
session.load();

watchEffect(() => {
	document.documentElement.dataset.theme = theme.resolved;
	document.documentElement.lang = i18n.locale;
	dayjs.locale(i18n.locale);
	document.title = session.info?.business.name ?? session.pub?.name ?? t('app.name');
});

const redirect = computed(() =>
	!routerReady.value
		? null
		: redirectFor(
		{
			loaded: session.loaded,
			isApp: isApp(),
			hasServer: !!app.server,
			needsSetup: !!session.pub?.needs_setup,
			user: session.user,
			isPersonal: session.isPersonal
		},
		route.path
	)
);
const pending = computed(() => !routerReady.value || (!!redirect.value && redirect.value !== route.path));
watch(redirect, (to) => to && to !== route.path && router.replace(to), { immediate: true });
watch(
	() => !!session.user,
	(signedIn) => (signedIn ? notifications.start() : notifications.stop()),
	{ immediate: true }
);
</script>
