<!-- Sign-in with phone number or email and password. -->
<template>
	<AuthLayout :title="t('auth.sign_in_to', { name: session.pub?.name ?? t('app.name') })" :lead="t('auth.sign_in_lead')">
		<form class="flex w-full flex-1 flex-col gap-4" @submit.prevent="submit">
			<TextInput v-model="login" size="md" :label="t('auth.login_label')" autocomplete="username" inputmode="email" required>
				<template #prefix><Icon name="smartphone" :size="14" /></template>
			</TextInput>
			<PasswordInput
				v-model="password"
				size="md"
				:label="t('auth.password')"
				autocomplete="current-password"
				required
				:aria-invalid="error === 'auth.invalid_credentials' || undefined"
			/>
			<ErrorMessage v-if="error" :message="error === 'auth.invalid_credentials' ? t('auth.wrong_login') : tError(error)" />
			<Button class="mt-auto w-full" variant="solid" size="md" type="submit" :loading="busy" :label="t('auth.sign_in')" />
		</form>
		<template #footer><Icon name="key" :size="13" class="mt-0.5" />{{ t('auth.forgot') }}</template>
	</AuthLayout>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useRouter } from 'vue-router';
import { Button, ErrorMessage, TextInput } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import AuthLayout from '#lib/auth/AuthLayout.vue';
import PasswordInput from '#lib/components/PasswordInput.vue';
import Icon from '#lib/components/Icon.vue';
import { t, tError } from '#lib/i18n/index.js';
import { clientField, session, type SessionInfo } from '#lib/session.js';

const router = useRouter();
const login = ref('');
const password = ref('');
const error = ref<string | null>(null);
const busy = ref(false);

async function submit() {
	busy.value = true;
	error.value = null;
	try {
		const info = await post<SessionInfo>('/auth/login', { login: login.value, password: password.value, ...clientField() });
		await session.signedIn(info);
		router.replace(info.user.is_admin && !session.isPersonal ? '/' : '/me');
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}
</script>
