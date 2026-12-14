<!--
  Account menu: view switch for admins who also clock in, language, theme,
  change password, sign out. Choices are saved to the account. Opens from
  the trigger in the default slot.
-->
<template>
	<Popover v-model:open="open" :side="side" align="start">
		<template #trigger><slot /></template>
		<template #default>
			<div v-if="user" class="w-72 p-1.5 text-base" role="menu" :aria-label="t('sidebar.account_menu')">
				<div class="flex flex-col gap-0.5 px-2 py-1.5">
					<span class="text-base-medium text-ink-gray-8">{{ user.name }}</span>
					<span class="text-sm text-ink-gray-5">{{ sub }}</span>
				</div>
				<template v-if="user.is_admin && user.employee_id">
					<hr class="my-1 border-outline-gray-1" />
					<p class="px-2 py-1 text-xs text-ink-gray-5">{{ t('account.view') }}</p>
					<button v-for="m in MODES" :key="m.mode" type="button" role="menuitemradio" :aria-checked="session.mode === m.mode" class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left hover:bg-surface-gray-2" @click="switchMode(m.mode)">
						<Icon :name="m.icon" />
						<span class="flex min-w-0 flex-1 flex-col"><span class="text-ink-gray-8">{{ t(m.title) }}</span><span class="text-sm text-ink-gray-5">{{ t(m.sub) }}</span></span>
						<Icon v-if="session.mode === m.mode" name="check" :size="14" />
					</button>
				</template>
				<hr class="my-1 border-outline-gray-1" />
				<div class="flex items-center gap-2 px-2 py-1.5">
					<Icon name="globe" />
					<span class="flex-1 text-ink-gray-8">{{ t('language.label') }}</span>
					<TabButtons :options="[{ value: 'id', label: 'ID' }, { value: 'en', label: 'EN' }]" :model-value="i18n.locale" @update:model-value="(v) => setLocale(v as Locale)" />
				</div>
				<div class="flex items-center gap-2 px-2 py-1.5">
					<Icon :name="theme.resolved === 'dark' ? 'moon' : 'sun'" />
					<span class="flex-1 text-ink-gray-8">{{ t('theme.label') }}</span>
					<Select class="w-32" :aria-label="t('theme.label')" :options="themes" :model-value="theme.preference" @update:model-value="(v) => setTheme(v as ThemePreference)" />
				</div>
				<button type="button" role="menuitem" class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-ink-gray-8 hover:bg-surface-gray-2" @click="(pwOpen = true), (open = false)">
					<Icon name="key" />{{ t('account.change_password') }}
				</button>
				<button type="button" role="menuitem" class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-ink-gray-8 hover:bg-surface-gray-2" @click="logout">
					<Icon name="logout" />{{ t('account.sign_out') }}
				</button>
			</div>
		</template>
	</Popover>
	<Modal v-model:open="pwOpen" :title="t('account.change_password')" size="sm">
		<form id="pw-form" class="flex flex-col gap-4" @submit.prevent="changePassword">
			<PasswordInput :label="t('account.current_password')" autocomplete="current-password" required v-model="current" :aria-invalid="pwError?.code === 'auth.wrong_password' || undefined" />
			<PasswordInput :label="t('account.new_password')" :description="t('account.password_hint')" autocomplete="new-password" minlength="8" required v-model="next" />
			<ErrorMessage v-if="pwError" :message="tError(pwError.code)" />
		</form>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="pwOpen = false" />
				<Button variant="solid" type="submit" form="pw-form" :loading="saving" :label="t('common.save')" />
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { Button, ErrorMessage, Popover, Select, TabButtons } from 'frappe-ui';
import PasswordInput from '#lib/components/PasswordInput.vue';
import { ApiError, patch, post } from '#lib/api/client.js';
import Icon from '#lib/components/Icon.vue';
import Modal from '#lib/components/Modal.vue';
import type { IconName } from '#lib/components/icons.js';
import { toast } from '#lib/components/toast.js';
import { formatPhone } from '#lib/employees/logic.js';
import { i18n, t, tError, type Locale } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { theme, type ThemePreference } from '#lib/theme/theme.js';
import { notifications } from './notifications.js';

withDefaults(defineProps<{ side?: 'top' | 'bottom' | 'right' }>(), { side: 'top' });
const router = useRouter();
const open = ref(false);
const pwOpen = ref(false);
const current = ref('');
const next = ref('');
const pwError = ref<{ code: string } | null>(null);
const saving = ref(false);
const user = computed(() => session.user);
const sub = computed(() => {
	const u = user.value;
	if (!u) return '';
	return [u.phone ? formatPhone(u.phone) : u.email, u.is_admin ? t('account.role_admin') : t('account.role_employee')].filter(Boolean).join(' · ');
});
const MODES: { mode: 'business' | 'personal'; icon: IconName; title: string; sub: string }[] = [
	{ mode: 'business', icon: 'building', title: 'sidebar.manage_business', sub: 'account.admin_menu' },
	{ mode: 'personal', icon: 'user', title: 'sidebar.my_account', sub: 'account.own_records' }
];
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
function switchMode(mode: 'business' | 'personal') {
	session.setMode(mode);
	open.value = false;
	router.push(mode === 'business' ? '/' : '/me');
}
async function changePassword() {
	saving.value = true;
	pwError.value = null;
	try {
		await post('/account/password', { current: current.value, new: next.value });
		pwOpen.value = false;
		current.value = next.value = '';
		toast.show(t('account.password_changed'));
	} catch (err) {
		pwError.value = { code: err instanceof ApiError ? err.code : 'unknown' };
	} finally {
		saving.value = false;
	}
}
async function logout() {
	open.value = false;
	notifications.stop();
	await session.logout();
	router.push('/login');
}
</script>
