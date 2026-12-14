<!-- Add employee (03.3). Saving creates the account and returns an invite link. -->
<template>
	<Modal v-model:open="open" size="xl" :title="t('employees.add')">
		<form id="add-employee" class="flex flex-col gap-4" novalidate @submit.prevent="submit">
			<TextInput v-model="name" :label="t('employees.form.full_name')" required autocomplete="off" :error="fieldError('name')" />
			<TextInput v-model="position" :label="t('employees.form.position')" required autocomplete="off" :error="fieldError('position')" />
			<div class="grid gap-4 sm:grid-cols-2">
				<div class="flex flex-col gap-1.5">
					<Select v-model="locationId" :label="t('employees.form.location')" :options="locationOptions" :error="fieldError('location_id')" :empty-text="t('common.no_results')" :placeholder="t('employees.form.location')" />
					<RouterLink v-if="!locations.length" to="/settings/locations" class="text-p-sm text-ink-gray-5 underline">{{ t('employees.form.no_location') }}</RouterLink>
				</div>
				<TextInput v-model="joinDate" type="date" :label="t('employees.form.join_date')" :error="fieldError('join_date')" />
			</div>
			<FormSegments v-model="type" :label="t('employees.form.type')" :options="typeOptions" />
			<TextInput v-model="login" :label="t('employees.form.phone')" :description="t('employees.form.phone_help')" inputmode="tel" autocomplete="off" :error="fieldError('phone')" />
			<Alert theme="blue" :description="t('employees.form.later_note')" />
			<ErrorMessage v-if="error && !FIELDS.includes(error.field ?? '')" :message="tError(error.code)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="add-employee" :loading="busy">
					<template #prefix><Icon name="link" :size="14" /></template>
					{{ t('employees.form.save_invite') }}
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { RouterLink } from 'vue-router';
import { Alert, Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { post } from '#lib/api/client.js';
import { Icon, Modal } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import FormSegments from './FormSegments.vue';
import { errorOf, today, typeLabel } from './labels.js';
import { EMPLOYMENT_TYPES, type LinkCreated, type Location } from './types.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ locations: Location[] }>();
const emit = defineEmits<{ created: [r: { id: number; user_id: number; name: string; invite: LinkCreated | null }] }>();

const FIELDS = ['name', 'position', 'location_id', 'join_date', 'phone'];
const name = ref('');
const position = ref('');
const locationId = ref<number | null>(null);
const joinDate = ref(today());
const type = ref<string>('permanent');
const login = ref('');
const error = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);

const locationOptions = computed(() => props.locations.map((l) => ({ label: l.name, value: l.id })));
const typeOptions = EMPLOYMENT_TYPES.map((v) => ({ value: v as string, label: typeLabel(v) }));

watch(
	[open, () => props.locations],
	() => {
		if (open.value && locationId.value === null && props.locations.length) locationId.value = props.locations[0].id;
	},
	{ immediate: true }
);

const fieldError = (f: string) => (error.value?.field === f ? tError(error.value.code) : undefined);

async function submit() {
	busy.value = true;
	error.value = null;
	const contact = login.value.trim();
	const isEmail = contact.includes('@');
	try {
		const r = await post<{ id: number; user_id: number; invite: LinkCreated | null }>('/employees', {
			name: name.value,
			position: position.value,
			location_id: locationId.value,
			join_date: joinDate.value,
			employment_type: type.value,
			phone: isEmail ? undefined : contact,
			email: isEmail ? contact : undefined
		});
		emit('created', { ...r, name: name.value.trim() });
		open.value = false;
		name.value = position.value = login.value = '';
		type.value = 'permanent';
		joinDate.value = today();
	} catch (err) {
		const e = errorOf(err);
		// The server reports a missing/invalid login on `phone` or `email`; both are this one field.
		if (e.field === 'email') e.field = 'phone';
		error.value = e;
	} finally {
		busy.value = false;
	}
}
</script>
