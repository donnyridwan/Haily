<!-- Admin view of one announcement: full text, attachment, who has read it, delete. -->
<template>
	<Modal v-model:open="open" size="xl" :title="item?.title ?? ''">
		<div v-if="item" class="flex flex-col gap-4">
			<p class="flex items-center gap-1.5 text-sm text-ink-gray-5">
				<Icon :name="item.location_id ? 'building' : 'users'" :size="14" class="flex-none" />
				<span class="min-w-0">{{ item.location_name ?? t('announcements.all_employees') }} · {{ item.author_name ?? '–' }} · {{ detailWhen(item.created_at, session.tz) }}</span>
			</p>
			<p class="whitespace-pre-line text-p-base text-ink-gray-7">{{ item.body }}</p>
			<a v-if="item.attachment_name" :href="`/api/v1/announcements/${item.id}/attachment`" download class="flex items-center gap-2.5 rounded border border-outline-gray-2 px-3 py-2.5 text-base text-ink-gray-8 hover:bg-surface-gray-1">
				<Icon name="file" class="flex-none text-ink-gray-5" />
				<span class="min-w-0 flex-1 truncate">{{ item.attachment_name }}</span>
				<Icon name="download" class="flex-none text-ink-gray-5" />
			</a>
			<section class="flex flex-col gap-1">
				<h3 class="text-sm font-medium text-ink-gray-7">{{ t('announcements.reads_title', { n: readCount, total: reads?.length ?? item.audience }) }}</h3>
				<p v-if="!reads" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
				<p v-else-if="!reads.length" class="text-p-sm text-ink-gray-5">{{ t('announcements.reads_none') }}</p>
				<ul v-else class="divide-y divide-outline-gray-1">
					<li v-for="r in reads" :key="r.employee_id" class="flex items-center gap-2.5 py-2">
						<span class="min-w-0 flex-1 truncate text-base text-ink-gray-8">{{ r.name }}</span>
						<StatusBadge :tone="r.read_at ? 'green' : 'gray'" :label="t(r.read_at ? 'announcements.read' : 'announcements.unread')" />
					</li>
				</ul>
			</section>
		</div>
		<template #actions="{ close }">
			<div v-if="confirming" class="flex flex-wrap items-center justify-end gap-2">
				<span class="flex-1 text-p-sm text-ink-gray-6">{{ t('announcements.delete_confirm') }}</span>
				<Button :label="t('common.cancel')" @click="confirming = false" />
				<Button variant="solid" theme="red" :loading="busy" :label="t('common.delete')" @click="remove">
					<template #prefix><Icon name="trash" :size="14" /></template>
				</Button>
			</div>
			<div v-else class="flex items-center gap-2">
				<Button theme="red" :label="t('common.delete')" @click="confirming = true">
					<template #prefix><Icon name="trash" :size="14" /></template>
				</Button>
				<span class="flex-1" />
				<Button :label="t('common.close')" @click="close" />
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button } from 'frappe-ui';
import { ApiError, del, get } from '#lib/api/client.js';
import { Icon, Modal, StatusBadge, toast } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import type { Announcement, Read } from './types.js';
import { detailWhen } from './when.js';

const open = defineModel<boolean>('open', { default: false });
const props = defineProps<{ item: Announcement | null }>();
const emit = defineEmits<{ deleted: [] }>();

const reads = ref<Read[] | null>(null);
const confirming = ref(false);
const busy = ref(false);

watch(
	() => [open.value, props.item] as const,
	([o, item]) => {
		if (!o || !item) return;
		reads.value = null;
		confirming.value = false;
		get<Read[]>(`/announcements/${item.id}/reads`)
			.then((r) => (reads.value = r))
			.catch(() => (reads.value = []));
	},
	{ immediate: true }
);

const readCount = computed(() => reads.value?.filter((r) => r.read_at).length ?? 0);

async function remove() {
	if (!props.item) return;
	busy.value = true;
	try {
		await del(`/announcements/${props.item.id}`);
		toast.show(t('announcements.deleted'), 'ok');
		open.value = false;
		emit('deleted');
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
