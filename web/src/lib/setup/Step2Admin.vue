<!-- Setup 2 · admin account (+ "I also clock in"). The parent sends steps 1–2 to POST /setup. -->
<template>
	<form id="step-form" class="flex flex-col gap-4" @submit.prevent="submit">
		<TextInput v-model="draft.name" size="md" :label="t('setup.full_name')" required maxlength="100" autocomplete="name" autofocus :error="fieldError('admin_name')" />
		<TextInput v-model="draft.login" size="md" :label="t('setup.login')" :description="t('setup.login_help')" required autocomplete="username" inputmode="email" :error="fieldError('login')" />
		<div class="grid gap-4 md:grid-cols-2">
			<PasswordInput v-model="draft.password" size="md" :label="t('setup.password')" :description="t('setup.password_hint')" autocomplete="new-password" required :error="fieldError('password')" />
			<PasswordInput v-model="draft.confirm" size="md" :label="t('setup.password_confirm')" autocomplete="new-password" required :error="mismatch ? t('setup.password_mismatch') : undefined" />
		</div>
		<div class="flex items-center gap-3 rounded-6 border border-outline-gray-2 px-3.5 py-3">
			<span class="flex flex-1 flex-col gap-0.5">
				<span class="text-base-medium text-ink-gray-8">{{ t('setup.also_employee') }}</span>
				<span class="text-p-sm text-ink-gray-5">{{ t('setup.also_employee_text') }}</span>
			</span>
			<Toggle v-model:checked="draft.alsoEmployee" :label="t('setup.also_employee')" />
		</div>
		<ErrorMessage v-if="error && !FIELDS.includes(error.field ?? '')" :message="tError(error.code)" />
	</form>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { ErrorMessage, TextInput } from 'frappe-ui';
import PasswordInput from '#lib/components/PasswordInput.vue';
import { t, tError } from '#lib/i18n/index.js';
import Toggle from '#lib/settings/Toggle.vue';
import type { AdminDraft } from './types.js';

const draft = defineModel<AdminDraft>('draft', { required: true });
const props = withDefaults(defineProps<{ error?: { code: string; field?: string } | null }>(), { error: null });
const emit = defineEmits<{ next: [] }>();

const FIELDS = ['admin_name', 'login', 'password'];
const mismatch = ref(false);
const fieldError = (f: string) => (props.error?.field === f ? tError(props.error.code) : undefined);

function submit() {
	mismatch.value = draft.value.password !== draft.value.confirm;
	if (!mismatch.value) emit('next');
}
</script>
