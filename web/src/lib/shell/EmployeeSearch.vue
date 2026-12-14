<!-- Quick employee search (sidebar button, ⌘K / Ctrl+K). -->
<template>
	<Modal v-model:open="open" :title="t('sidebar.search_placeholder')" size="md">
		<TextInput v-model="q" autofocus :placeholder="t('sidebar.search_placeholder')" :aria-label="t('sidebar.search_placeholder')" @keydown.enter="rows[0] && pick(rows[0].id)">
			<template #prefix><Icon name="search" :size="14" /></template>
		</TextInput>
		<ul class="mt-3 flex flex-col">
			<li v-for="r in rows" :key="r.id">
				<button type="button" class="flex w-full items-center gap-2.5 rounded px-2 py-2 text-left hover:bg-surface-gray-2" @click="pick(r.id)">
					<Avatar :name="r.name" :src="r.has_photo ? `/api/v1/employees/${r.id}/photo` : null" size="md" />
					<span class="flex min-w-0 flex-col">
						<span class="text-base text-ink-gray-8">{{ r.name }}</span>
						<span class="text-sm text-ink-gray-5">{{ [r.position, r.location_name].filter(Boolean).join(' · ') }}</span>
					</span>
				</button>
			</li>
			<li v-if="!rows.length" class="px-2 py-4 text-center text-p-sm text-ink-gray-5">{{ t('common.no_results') }}</li>
		</ul>
	</Modal>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useRouter } from 'vue-router';
import { TextInput } from 'frappe-ui';
import { get, qs } from '#lib/api/client.js';
import Avatar from '#lib/components/Avatar.vue';
import Icon from '#lib/components/Icon.vue';
import Modal from '#lib/components/Modal.vue';
import { t } from '#lib/i18n/index.js';

type Row = { id: number; name: string; position: string; location_name: string; has_photo: boolean };
const open = defineModel<boolean>('open', { default: false });
const router = useRouter();
const q = ref('');
const rows = ref<Row[]>([]);
let timer: ReturnType<typeof setTimeout> | undefined;

watch([q, open], ([term, isOpen]) => {
	if (!isOpen) return;
	clearTimeout(timer);
	timer = setTimeout(async () => {
		const r = await get<Row[]>(`/employees${qs({ q: term, status: 'active' })}`).catch(() => []);
		rows.value = r.slice(0, 8);
	}, 150);
});

function pick(id: number) {
	open.value = false;
	q.value = '';
	router.push(`/employees/${id}`);
}
function onKey(e: KeyboardEvent) {
	if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
		e.preventDefault();
		open.value = true;
	}
}
onMounted(() => window.addEventListener('keydown', onKey));
onBeforeUnmount(() => window.removeEventListener('keydown', onKey));
</script>
