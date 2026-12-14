<!-- Announcements · Policies tab: list, write/edit panel, who confirmed. -->
<template>
	<div v-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="reload" /></div>
	<p v-else-if="!rows" class="px-4 py-10 text-center text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<Empty v-else-if="!rows.length" icon="file" :title="t('policies.empty_title')" :text="t('policies.empty_text')">
		<Button variant="solid" :label="t('policies.write')" @click="writeOpen = true">
			<template #prefix><Icon name="edit" :size="14" /></template>
		</Button>
	</Empty>
	<List v-else class="list-row-px-4 md:list-row-px-5" :columns="{ base: ['minmax(0,1fr)'], md: ['minmax(0,1fr)', '170px', '160px', '180px'] }">
		<ListHeader v-if="!viewport.phone">
			<ListHeaderCell>{{ t('policies.col_title') }}</ListHeaderCell>
			<ListHeaderCell class="max-md:hidden">{{ t('policies.col_audience') }}</ListHeaderCell>
			<ListHeaderCell class="max-md:hidden">{{ t('policies.col_acked') }}</ListHeaderCell>
			<ListHeaderCell class="max-md:hidden">{{ t('policies.col_updated') }}</ListHeaderCell>
		</ListHeader>
		<ListRows :items="rows" v-slot="{ item: p }">
			<ListRow class="py-2.5" @click="openDetail(p)">
				<ListCell class="flex-col !items-start gap-0.5">
					<span class="w-full truncate text-base-medium text-ink-gray-8">{{ p.title }}</span>
					<span class="w-full truncate text-sm text-ink-gray-5">{{ p.body }}</span>
					<span class="w-full truncate text-sm text-ink-gray-5 md:hidden">
						{{ p.location_name ?? t('policies.everyone') }} · {{ t('policies.acked_title', { n: p.acked, total: p.audience }) }}
					</span>
				</ListCell>
				<ListCell class="gap-2 text-base text-ink-gray-7 max-md:hidden">
					<Icon :name="p.location_id ? 'building' : 'users'" :size="14" class="flex-none text-ink-gray-5" />
					<span class="truncate">{{ p.location_name ?? t('policies.everyone') }}</span>
				</ListCell>
				<ListCell class="text-base text-ink-gray-7 max-md:hidden">{{ t('policies.acked_of', { n: p.acked, total: p.audience }) }}</ListCell>
				<ListCell class="text-base text-ink-gray-5 max-md:hidden">{{ t('policies.updated', { date: when(p.updated_at), v: p.version }) }}</ListCell>
			</ListRow>
		</ListRows>
	</List>

	<Modal v-model:open="writeOpen" size="xl" :title="t(edit?.id ? 'policies.edit_title' : 'policies.write')">
		<form v-if="edit" id="policy-form" class="flex flex-col gap-4" @submit.prevent="save">
			<TextInput v-model="edit.title" :label="t('policies.f_title')" required maxlength="120" :error="formError?.field === 'title' ? tError(formError.code) : undefined" />
			<Textarea v-model="edit.body" :label="t('policies.f_body')" :rows="10" required maxlength="20000" :error="formError?.field === 'body' ? tError(formError.code) : undefined" />
			<Select v-model="edit.location_id" :label="t('policies.col_audience')" :options="audienceOptions" :placeholder="t('policies.everyone')" :empty-text="t('common.no_results')" />
			<div v-if="edit.attachment_name && !edit.remove && !edit.file" class="flex flex-col gap-1.5">
				<span class="text-xs text-ink-gray-5">{{ t('common.attachment') }}</span>
				<span class="flex items-center gap-2 text-base text-ink-gray-8">
					<Icon name="paperclip" :size="14" class="text-ink-gray-5" />
					<span class="min-w-0 truncate">{{ edit.attachment_name }}</span>
					<Button variant="ghost" theme="red" size="sm" :label="t('common.delete')" @click="edit.remove = true" />
				</span>
			</div>
			<AttachmentField v-else v-model:file="edit.file" :label="t('common.attachment')" />
			<p v-if="edit.id" class="text-p-sm text-ink-gray-5">{{ t('policies.version_note') }}</p>
			<ErrorMessage v-if="formError && !formError.field" :message="tError(formError.code)" />
		</form>
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="writeOpen = false" />
				<Button variant="solid" type="submit" form="policy-form" :loading="busy" :label="t(edit?.id ? 'common.save' : 'policies.publish')">
					<template #prefix><Icon name="send" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>

	<Modal v-model:open="detailOpen" size="xl" :title="detail?.title ?? ''" :description="detail ? t('policies.updated', { date: when(detail.updated_at), v: detail.version }) : ''">
		<div v-if="detail" class="flex flex-col gap-3">
			<p class="whitespace-pre-wrap text-p-base text-ink-gray-7">{{ detail.body }}</p>
			<a v-if="detail.attachment_name" :href="`/api/v1/policies/${detail.id}/attachment`" target="_blank" rel="noopener" class="inline-flex items-center gap-1.5 text-base text-ink-gray-8 underline">
				<Icon name="paperclip" :size="14" />{{ detail.attachment_name }}
			</a>
			<template v-if="acks">
				<h3 class="mt-2 text-sm font-medium text-ink-gray-7">{{ t('policies.acked_title', { n: acks.acked.length, total: acks.acked.length + acks.pending.length }) }}</h3>
				<p v-if="acks.pending.length" class="text-p-sm text-ink-gray-5">{{ t('policies.pending_list', { names: acks.pending.map((x) => x.name).join(', ') }) }}</p>
			</template>
		</div>
		<template #actions>
			<div v-if="detail" class="flex items-center gap-2">
				<Button theme="red" :label="t('common.delete')" @click="remove(detail)">
					<template #prefix><Icon name="trash" :size="14" /></template>
				</Button>
				<span class="flex-1" />
				<Button :label="t('common.edit')" @click="openEdit(detail)">
					<template #prefix><Icon name="edit" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch, watchEffect } from 'vue';
import { Button, ErrorMessage, Select, TextInput, Textarea } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import { ApiError, del, get, upload } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon, Modal, toast } from '#lib/components/index.js';
import { formatDate, isoDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import AttachmentField from '#lib/requests/AttachmentField.vue';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import { viewport } from '#lib/viewport.js';
import type { Acks, AdminPolicy } from './types.js';

const writeOpen = defineModel<boolean>('writeOpen', { default: false });
const count = defineModel<number | undefined>('count');
const props = defineProps<{ locations: { id: number; name: string }[] }>();

type Edit = { id: number | null; title: string; body: string; location_id: string; attachment_name: string | null; file: File | null; remove: boolean };

const { data: rows, error, reload } = useGet<AdminPolicy[]>('/policies');
watchEffect(() => (count.value = rows.value?.length));
const edit = ref<Edit | null>(null);
const formError = ref<ApiError | null>(null);
const busy = ref(false);
const detail = ref<AdminPolicy | null>(null);
const acks = ref<Acks | null>(null);
const detailOpen = ref(false);

const audienceOptions = computed(() => [{ label: t('policies.everyone'), value: '' }, ...props.locations.map((l) => ({ label: l.name, value: String(l.id) }))]);

watch(writeOpen, (o) => {
	if (o && !edit.value) edit.value = { id: null, title: '', body: '', location_id: '', attachment_name: null, file: null, remove: false };
	if (!o) edit.value = null;
	formError.value = null;
});

function openEdit(p: AdminPolicy) {
	detailOpen.value = false;
	edit.value = { id: p.id, title: p.title, body: p.body, location_id: p.location_id ? String(p.location_id) : '', attachment_name: p.attachment_name, file: null, remove: false };
	writeOpen.value = true;
}

async function openDetail(p: AdminPolicy) {
	detail.value = p;
	acks.value = null;
	detailOpen.value = true;
	acks.value = await get<Acks>(`/policies/${p.id}/acks`).catch(() => null);
}

async function save() {
	const e = edit.value;
	if (!e) return;
	busy.value = true;
	formError.value = null;
	try {
		await upload(e.id ? `/policies/${e.id}` : '/policies', {
			title: e.title,
			body: e.body,
			location_id: e.location_id || null,
			file: e.file,
			remove_attachment: e.remove ? '1' : null
		});
		toast.show(t(e.id ? 'policies.saved' : 'policies.published'));
		writeOpen.value = false;
		reload();
	} catch (err) {
		formError.value = err instanceof ApiError ? err : new ApiError(0, 'unknown');
	} finally {
		busy.value = false;
	}
}

async function remove(p: AdminPolicy) {
	try {
		await del(`/policies/${p.id}`);
		detailOpen.value = false;
		toast.show(t('policies.deleted'));
		reload();
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : null), 'error');
	}
}

const when = (ts: string) => formatDate(isoDate(new Date(ts), session.tz));
</script>
