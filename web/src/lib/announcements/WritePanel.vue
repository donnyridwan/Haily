<!-- Write an announcement: title, body, audience (all or one location), optional attachment. -->
<template>
	<Modal v-model:open="open" size="xl" :title="t('announcements.write')">
		<form id="announcement-form" class="flex flex-col gap-4" @submit.prevent="submit">
			<TextInput v-model="title" :label="t('announcements.f_title')" maxlength="120" required :error="fieldError('title')" />
			<Textarea v-model="body" :label="t('announcements.f_body')" :rows="4" maxlength="5000" required :error="fieldError('body')" />
			<RadioGroup v-model="audience" :label="t('announcements.f_audience')" padded :error="fieldError('location_id')">
				<Radio value="all" :label="t('announcements.all_employees')" :description="t('announcements.people', { n: everyone })" />
				<Radio v-if="locations.length" value="location" :label="t('announcements.one_location')" />
			</RadioGroup>
			<Select
				v-if="audience === 'location'"
				v-model="locationId"
				:aria-label="t('announcements.choose_location')"
				:placeholder="t('announcements.choose_location')"
				:options="locations.map((l) => ({ label: `${l.name} · ${t('announcements.people', { n: l.employee_count })}`, value: String(l.id) }))"
				:empty-text="t('common.no_results')"
			/>
			<div class="flex flex-col gap-1.5">
				<AttachmentField v-model:file="file" :label="t('common.attachment')" />
				<ErrorMessage v-if="fieldError('file')" :message="fieldError('file')" />
			</div>
			<p class="flex gap-2 rounded border border-outline-gray-1 bg-surface-gray-1 px-3 py-2.5 text-p-sm text-ink-gray-7">
				<Icon name="info" :size="15" class="mt-0.5 flex-none" />{{ t('announcements.write_note') }}
			</p>
		</form>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="open = false" />
				<Button variant="solid" type="submit" form="announcement-form" :loading="busy" :label="t('announcements.publish')">
					<template #prefix><Icon name="send" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, Radio, RadioGroup, Select, TextInput, Textarea } from 'frappe-ui';
import { ApiError, upload } from '#lib/api/client.js';
import { Icon, Modal, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import AttachmentField from '#lib/requests/AttachmentField.vue';

type Location = { id: number; name: string; employee_count: number };

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ locations: Location[] }>();
const emit = defineEmits<{ published: [] }>();

const title = ref('');
const body = ref('');
const audience = ref<'all' | 'location'>('all');
const locationId = ref('');
const file = ref<File | null>(null);
const busy = ref(false);
const error = ref<ApiError | null>(null);

watch(open, (o) => {
	if (!o) return;
	title.value = body.value = locationId.value = '';
	audience.value = 'all';
	file.value = null;
	error.value = null;
});

const everyone = computed(() => props.locations.reduce((n, l) => n + l.employee_count, 0));
const fieldError = (f: string) => (error.value?.field === f ? tError(error.value.code) : undefined);

async function submit() {
	if (audience.value === 'location' && !locationId.value) {
		error.value = new ApiError(400, 'validation.required', 'location_id');
		return;
	}
	busy.value = true;
	error.value = null;
	try {
		await upload('/announcements', { title: title.value, body: body.value, location_id: audience.value === 'location' ? locationId.value : null, file: file.value });
		toast.show(t('announcements.published'), 'ok');
		open.value = false;
		emit('published');
	} catch (err) {
		error.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
		if (!error.value.field) toast.show(tError(error.value.code), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
