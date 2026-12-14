<!-- Employee profile: own data (read-only), documents, warnings, settings, view switch, sign out. -->
<template>
	<PageHeader :title="t('profile.title')" />
	<input ref="photoInput" type="file" accept="image/jpeg,image/png,image/webp" hidden @change="uploadPhoto" />
	<div class="flex min-h-full flex-col gap-3 p-4">
		<ErrorMessage v-if="loadError" :message="tError(loadError)" />
		<div class="flex items-center gap-3">
			<button type="button" class="relative rounded-full" :aria-label="t('profile.photo_change')" @click="photoInput?.click()">
				<Avatar :name="emp?.name ?? session.user?.name ?? ''" :src="photo" size="3xl" />
				<span class="absolute -bottom-0.5 -right-0.5 grid size-5 place-items-center rounded-full border border-outline-gray-2 bg-surface-base text-ink-gray-5"><Icon name="camera" :size="11" /></span>
			</button>
			<div class="flex min-w-0 flex-col gap-0.5">
				<span class="truncate text-lg-medium text-ink-gray-8">{{ emp?.name ?? session.user?.name }}</span>
				<span v-if="emp" class="truncate text-sm text-ink-gray-5">{{ emp.position }} · {{ emp.location_name }}</span>
			</div>
		</div>

		<ul class="divide-y divide-outline-gray-1 overflow-hidden rounded-lg border border-outline-gray-2">
			<li v-for="r in rows" :key="r.label">
				<component :is="r.to ? RouterLink : 'button'" :to="r.to" :type="r.to ? undefined : 'button'" class="flex min-h-[50px] w-full items-center gap-3 px-3.5 text-left text-base text-ink-gray-8 hover:bg-surface-gray-2" @click="r.click?.()">
					<Icon :name="r.icon" :size="17" class="text-ink-gray-7" />
					<span class="min-w-0 flex-1 truncate">{{ r.label }}</span>
					<span v-if="r.meta" class="text-sm text-ink-gray-5">{{ r.meta }}</span>
					<Icon name="chevronRight" :size="14" class="text-ink-gray-5" />
				</component>
			</li>
		</ul>

		<section v-if="emp" class="flex flex-col gap-2.5 rounded-lg border border-outline-gray-2 bg-surface-base p-3.5">
			<h2 class="text-base-medium text-ink-gray-8">{{ t('profile.personal') }}</h2>
			<dl class="grid grid-cols-[110px_minmax(0,1fr)] gap-x-3 gap-y-2 text-sm">
				<template v-for="[k, v] in personal" :key="k">
					<dt class="text-ink-gray-5">{{ t(k) }}</dt>
					<dd class="break-words text-ink-gray-8">{{ v }}</dd>
				</template>
			</dl>
			<p class="text-sm text-ink-gray-5">
				{{ t('profile.wrong') }}
				<RouterLink to="/me/profile/edit" class="inline-flex items-center gap-0.5 font-medium text-ink-blue-6">{{ t('profile.request_change') }}<Icon name="chevronRight" :size="12" /></RouterLink>
			</p>
		</section>

		<section class="flex flex-col gap-2.5 rounded-lg border border-outline-gray-2 bg-surface-base p-3.5">
			<h2 class="text-base-medium text-ink-gray-8">{{ t('profile.settings') }}</h2>
			<div class="flex min-h-9 items-center gap-3">
				<Icon name="globe" :size="17" class="text-ink-gray-7" />
				<span class="flex-1 text-base text-ink-gray-8">{{ t('language.label') }}</span>
				<TabButtons :aria-label="t('language.label')" :options="[{ value: 'id', label: 'ID' }, { value: 'en', label: 'EN' }]" :model-value="i18n.locale" @update:model-value="(v) => setLocale(v as Locale)" />
			</div>
			<div class="flex min-h-9 items-center gap-3">
				<Icon :name="theme.resolved === 'dark' ? 'moon' : 'sun'" :size="17" class="text-ink-gray-7" />
				<span class="flex-1 text-base text-ink-gray-8">{{ t('theme.label') }}</span>
				<Select class="w-32" :aria-label="t('theme.label')" :options="themes" :empty-text="t('common.no_results')" :model-value="theme.preference" @update:model-value="(v) => setTheme(v as ThemePreference)" />
			</div>
		</section>

		<span class="flex-1"></span>
		<Button size="lg" class="w-full !text-ink-red-6" :label="t('profile.sign_out')" @click="signOut">
			<template #prefix><Icon name="logout" :size="18" /></template>
		</Button>
	</div>

	<Modal v-model:open="pwOpen" :title="t('profile.change_password')" size="sm">
		<form id="me-pw-form" class="flex flex-col gap-4" @submit.prevent="changePassword">
			<TextInput v-model="current" type="password" :label="t('profile.current_password')" autocomplete="current-password" :aria-invalid="pwError?.field === 'current' || undefined" :error="pwError?.field === 'current' ? tError(pwError.code) : undefined" />
			<TextInput v-model="next" type="password" :label="t('profile.new_password')" :description="t('profile.password_hint')" autocomplete="new-password" :aria-invalid="pwError?.field === 'new' || pwError?.code === 'auth.password_too_short' || undefined" />
			<ErrorMessage v-if="pwError && pwError.field !== 'current'" :message="tError(pwError.code)" />
		</form>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="pwOpen = false" />
				<Button variant="solid" type="submit" form="me-pw-form" :loading="saving" :disabled="!current || next.length < 8" :label="t('common.save')" />
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from 'vue';
import { RouterLink, useRouter } from 'vue-router';
import { Button, ErrorMessage, Select, TabButtons, TextInput } from 'frappe-ui';
import { get, patch, post, upload } from '#lib/api/client.js';
import { Avatar, Icon, Modal, toast, type IconName } from '#lib/components/index.js';
import { errorOf, typeLabel } from '#lib/employees/labels.js';
import { formatPhone, latestContractEnd, maskAccount } from '#lib/employees/logic.js';
import type { Asset, DocumentRow, EmployeeDetail, WarningRow } from '#lib/employees/types.js';
import { formatDate } from '#lib/format.js';
import { i18n, t, tError, type Locale } from '#lib/i18n/index.js';
import type { MyPolicy } from '#lib/policies/types.js';
import { session } from '#lib/session.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { theme, type ThemePreference } from '#lib/theme/theme.js';

const router = useRouter();
const photoInput = useTemplateRef<HTMLInputElement>('photoInput');
const emp = ref<EmployeeDetail | null>(null);
const docs = ref<DocumentRow[] | null>(null);
const warnings = ref<WarningRow[] | null>(null);
const unread = ref<number | null>(null);
const policiesNew = ref<number | null>(null);
const assetsHeld = ref<number | null>(null);
const loadError = ref<string | null>(null);
const photoVersion = ref(0);

const pwOpen = ref(false);
const current = ref('');
const next = ref('');
const pwError = ref<{ code: string; field?: string } | null>(null);
const saving = ref(false);

async function loadEmp(id: number) {
	try {
		emp.value = await get<EmployeeDetail>(`/employees/${id}`);
		loadError.value = null;
	} catch (err) {
		loadError.value = errorOf(err).code;
	}
}

watch(
	() => session.user?.employee_id ?? null,
	(id) => {
		if (!id) return;
		loadEmp(id);
		get<DocumentRow[]>(`/employees/${id}/documents`).then((d) => (docs.value = d), () => (docs.value = []));
		get<WarningRow[]>(`/employees/${id}/warnings`).then((w) => (warnings.value = w), () => (warnings.value = []));
		get<{ unread: number }>('/announcements').then((a) => (unread.value = a.unread), () => {});
		get<MyPolicy[]>('/policies?mine=1').then((p) => (policiesNew.value = p.filter((x) => !x.acked).length), () => {});
		get<Asset[]>('/me/assets').then((a) => (assetsHeld.value = a.filter((x) => !x.returned_on).length), () => {});
	},
	{ immediate: true }
);

const contractEnd = computed(() => (docs.value ? latestContractEnd(docs.value) : null));
const activeWarnings = computed(() => warnings.value?.filter((w) => w.active).length ?? 0);
const photo = computed(() => (emp.value?.has_photo ? `/api/v1/employees/${emp.value.id}/photo?v=${photoVersion.value}` : null));

type Row = { to?: string; click?: () => void; icon: IconName; label: string; meta?: string };
const rows = computed<Row[]>(() => {
	const w = warnings.value;
	const list: Row[] = [
		{ to: '/me/profile/documents', icon: 'folder', label: t('profile.my_documents'), meta: docs.value ? t('profile.documents_count', { n: docs.value.length }) : '' },
		{ to: '/me/profile/warnings', icon: 'flag', label: t('profile.warnings'), meta: !w ? '' : activeWarnings.value ? t('profile.warnings_active', { n: activeWarnings.value }) : w.length ? '' : t('profile.none') },
		{ to: '/me/policies', icon: 'file', label: t('profile.policies'), meta: policiesNew.value ? t('profile.new_count', { n: policiesNew.value }) : '' },
		{ to: '/me/profile/assets', icon: 'layers', label: t('profile.assets'), meta: assetsHeld.value ? t('profile.assets_count', { n: assetsHeld.value }) : '' },
		{ to: '/me/info', icon: 'megaphone', label: t('profile.announcements'), meta: unread.value ? t('profile.new_count', { n: unread.value }) : '' },
		{ click: () => ((pwOpen.value = true), (pwError.value = null)), icon: 'key', label: t('profile.change_password') }
	];
	// Admins who also clock in come here through "My account"; this takes them back.
	if (session.user?.is_admin) list.push({ click: toBusiness, icon: 'building', label: t('sidebar.manage_business'), meta: t('account.admin_menu') });
	return list;
});

const personal = computed<[string, string][]>(() => {
	const e = emp.value;
	if (!e) return [];
	return [
		['profile.employee_no', e.employee_no || '–'],
		['profile.join_date', formatDate(e.join_date)],
		['profile.type', contractEnd.value ? t('profile.contract_until', { date: formatDate(contractEnd.value) }) : typeLabel(e.employment_type)],
		['profile.phone', formatPhone(e.phone) || e.email || '–'],
		['profile.bank', [e.bank_name, maskAccount(e.bank_account)].filter(Boolean).join(' ') || '–']
	];
});

const themes = computed(() => [
	{ value: 'light', label: t('theme.light') },
	{ value: 'dark', label: t('theme.dark') },
	{ value: 'system', label: t('theme.system') }
]);

async function setLocale(locale: Locale) {
	i18n.set(locale);
	await patch('/account', { locale }).catch(() => {});
}
async function setTheme(pref: ThemePreference) {
	theme.set(pref);
	await patch('/account', { theme: pref }).catch(() => {});
}
function toBusiness() {
	session.setMode('business');
	router.push('/');
}

async function changePassword() {
	saving.value = true;
	pwError.value = null;
	try {
		await post('/account/password', { current: current.value, new: next.value });
		pwOpen.value = false;
		current.value = next.value = '';
		toast.show(t('profile.password_changed'));
	} catch (err) {
		pwError.value = errorOf(err);
	} finally {
		saving.value = false;
	}
}

async function uploadPhoto(e: Event) {
	const input = e.currentTarget as HTMLInputElement;
	const file = input.files?.[0];
	if (file && emp.value) {
		try {
			await upload(`/employees/${emp.value.id}/photo`, { file });
			await loadEmp(emp.value.id);
			photoVersion.value++;
			toast.show(t('profile.photo_saved'));
		} catch (err) {
			toast.show(tError(errorOf(err).code), 'error');
		}
	}
	input.value = '';
}

async function signOut() {
	notifications.stop();
	await session.logout();
	router.push('/login');
}
</script>
