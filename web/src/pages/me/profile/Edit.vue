<!-- Employee asks to change their contact or bank data; an admin approves it. -->
<template>
	<PageHeader :title="t('profile.change.title')" back="/me/profile" close :bell="false" />
	<Page size="narrow" class="min-h-full">
		<template v-if="!values">
			<ErrorMessage v-if="error" :message="tError(error.code)" />
			<p v-else class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		</template>
		<form v-else class="flex flex-1 flex-col gap-6" @submit.prevent="submit">
			<fieldset v-for="g in GROUPS" :key="g.title" class="flex flex-col gap-3">
				<legend class="mb-3 text-lg-semibold text-ink-gray-9">{{ t(g.title) }}</legend>
				<template v-for="f in g.fields" :key="f">
					<Textarea v-if="f === 'address'" v-model="values[f]" :label="t(`requests.profile_field.${f}`)" maxlength="300" :aria-invalid="error?.field === f || undefined" />
					<TextInput v-else v-model="values[f]" :label="t(`requests.profile_field.${f}`)" :maxlength="f === 'bank_account' ? 40 : 100" :inputmode="f.endsWith('phone') ? 'tel' : undefined" :aria-invalid="error?.field === f || undefined" />
				</template>
			</fieldset>
			<div class="flex flex-col gap-3 border-t border-outline-gray-1 pt-6">
				<Textarea v-model="reason" maxlength="1000">
					<template #label>{{ t('profile.change.reason') }} <span class="text-ink-gray-4">{{ t('common.optional') }}</span></template>
				</Textarea>
				<AttachmentField v-model:file="file" :label="t('profile.change.proof')" />
			</div>
			<Alert theme="blue" :description="t('profile.change.note')" />
			<ErrorMessage v-if="error" :message="tError(error.code)" />
			<span class="flex-1 md:hidden"></span>
			<Button variant="solid" size="lg" type="submit" class="w-full md:w-auto md:self-start" :loading="busy" :disabled="changed.length === 0" :label="t('requests.form.submit')" />
		</form>
	</Page>
</template>

<script setup lang="ts">
import { computed, ref, watchEffect } from 'vue';
import { useRouter } from 'vue-router';
import { Alert, Button, ErrorMessage, Textarea, TextInput } from 'frappe-ui';
import { ApiError, get, upload } from '#lib/api/client.js';
import { formatPhone } from '#lib/employees/logic.js';
import type { EmployeeDetail } from '#lib/employees/types.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import AttachmentField from '#lib/requests/AttachmentField.vue';
import { PROFILE_FIELDS, type ProfileField } from '#lib/requests/types.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const GROUPS: { title: string; fields: ProfileField[] }[] = [
	{ title: 'profile.change.contact', fields: ['phone', 'address'] },
	{ title: 'profile.change.emergency', fields: ['emergency_name', 'emergency_phone'] },
	{ title: 'profile.change.bank', fields: ['bank_name', 'bank_account', 'bank_holder'] }
];

const router = useRouter();
const initial = ref<Record<ProfileField, string> | null>(null);
const values = ref<Record<ProfileField, string> | null>(null);
const reason = ref('');
const file = ref<File | null>(null);
const error = ref<ApiError | null>(null);
const busy = ref(false);

const asApiError = (e: unknown) => (e instanceof ApiError ? e : new ApiError(0, 'unknown'));

watchEffect(() => {
	const id = session.user?.employee_id;
	if (!id) return;
	get<EmployeeDetail>(`/employees/${id}`)
		.then((e) => {
			const v = Object.fromEntries(PROFILE_FIELDS.map((f) => [f, f === 'phone' ? formatPhone(e.phone) : (e[f] ?? '')])) as Record<ProfileField, string>;
			initial.value = { ...v };
			values.value = v;
		})
		.catch((e) => (error.value = asApiError(e)));
});

const changed = computed(() => (values.value && initial.value ? PROFILE_FIELDS.filter((f) => values.value![f].trim() !== initial.value![f].trim()) : []));

async function submit() {
	if (!values.value) return;
	busy.value = true;
	error.value = null;
	try {
		const fields = Object.fromEntries(changed.value.map((f) => [f, values.value![f].trim()]));
		const r = await upload<{ id: number }>('/me/requests', { kind: 'profile', ...fields, reason: reason.value.trim() || null, file: file.value });
		router.replace(`/me/requests/new/sent?id=${r.id}`);
	} catch (err) {
		error.value = asApiError(err);
	} finally {
		busy.value = false;
	}
}
</script>
