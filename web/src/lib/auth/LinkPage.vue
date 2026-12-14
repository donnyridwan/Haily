<!-- Invite (/i/…) and password reset (/r/…) links: set a password, then sign in. -->
<template>
	<AuthLayout v-if="loadError" :title="t('auth.link_problem')" :lead="tError(loadError)">
		<Button class="w-full" size="md" route="/login" :label="t('auth.go_to_sign_in')" />
	</AuthLayout>
	<AuthLayout
		v-else-if="info"
		:title="t('auth.hello', { name: info.name })"
		:lead="info.kind === 'invite' ? t('auth.invite_lead', { business: info.business_name }) : t('auth.reset_lead')"
	>
		<form class="flex w-full flex-1 flex-col gap-4" @submit.prevent="submit">
			<div v-if="info.login" class="flex flex-col gap-1.5">
				<span class="text-sm text-ink-gray-6">{{ t('auth.signs_in_with') }}</span>
				<span class="flex h-8 items-center gap-2 rounded-4 bg-surface-gray-2 px-2.5 text-base text-ink-gray-8"><Icon name="smartphone" :size="14" class="text-ink-gray-5" />{{ info.login }}</span>
			</div>
			<PasswordInput v-model="password" size="md" :label="t('auth.new_password')" :description="t('auth.password_min')" autocomplete="new-password" required :aria-invalid="error === 'auth.password_too_short' || undefined" />
			<PasswordInput v-model="confirm" size="md" :label="t('auth.confirm_password')" autocomplete="new-password" required :aria-invalid="error === 'mismatch' || undefined" />
			<ErrorMessage v-if="error" :message="error === 'mismatch' ? t('auth.password_mismatch') : tError(error)" />
			<Button class="mt-auto w-full" variant="solid" size="md" type="submit" :loading="busy" :label="t('auth.save_and_sign_in')" />
		</form>
		<div v-if="apkUrl && info.kind === 'invite'" class="flex w-full flex-col gap-2.5 rounded-6 border border-outline-gray-2 p-3.5">
			<span class="flex items-center gap-2 text-base-medium text-ink-gray-8"><Icon name="smartphone" />{{ t('auth.app_title') }}</span>
			<p class="text-p-sm text-ink-gray-5">{{ t('auth.app_text') }}</p>
			<img class="size-40 self-center max-md:hidden" :src="`/api/v1/qr.svg?text=${encodeURIComponent(href)}`" :alt="t('auth.app_qr')" />
			<Button class="w-full" :href="apkUrl" :label="t('auth.app_download')">
				<template #prefix><Icon name="download" /></template>
			</Button>
		</div>
		<template #footer><Icon name="clock" :size="13" class="mt-0.5" />{{ t('auth.link_valid_until', { date: formatDate(info.expires_at.slice(0, 10)) }) }}</template>
	</AuthLayout>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { Button, ErrorMessage } from 'frappe-ui';
import { ApiError, get, post } from '#lib/api/client.js';
import { isApp, type Manifest } from '#lib/app/native.js';
import Icon from '#lib/components/Icon.vue';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { clientField, session, type SessionInfo } from '#lib/session.js';
import AuthLayout from './AuthLayout.vue';
import PasswordInput from '#lib/components/PasswordInput.vue';

type Info = { kind: 'invite' | 'reset'; name: string; login: string | null; business_name: string; expires_at: string };
const props = defineProps<{ token: string }>();
const router = useRouter();

const info = ref<Info | null>(null);
const loadError = ref<string | null>(null);
const password = ref('');
const confirm = ref('');
const error = ref<string | null>(null);
const busy = ref(false);
/** In the browser: offer the Android app when this server has one. */
const apkUrl = ref<string | null>(null);
const href = location.href;

onMounted(() => {
	if (!isApp()) get<Manifest>('/app/manifest').then((m) => (apkUrl.value = m.apk_url)).catch(() => {});
	get<Info>(`/links/${encodeURIComponent(props.token)}`)
		.then((r) => (info.value = r))
		.catch((e) => (loadError.value = e instanceof ApiError ? e.code : 'unknown'));
});

async function submit() {
	error.value = null;
	if (password.value.length < 8) return void (error.value = 'auth.password_too_short');
	if (password.value !== confirm.value) return void (error.value = 'mismatch');
	busy.value = true;
	try {
		const s = await post<SessionInfo>(`/links/${encodeURIComponent(props.token)}`, { password: password.value, ...clientField() });
		await session.signedIn(s);
		router.replace(s.user.is_admin ? '/' : '/me');
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}
</script>
