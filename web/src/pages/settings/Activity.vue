<!-- 08.8 Activity log: read-only, newest first, filter by action type, actor and day, paged by id. -->
<template>
	<SettingsTitle :title="t('settings.nav.activity')" :subtitle="t('settings.activity.subtitle')" />

	<div class="flex flex-wrap items-center gap-2">
		<Select v-model="action" :aria-label="t('settings.activity.filter_action')" :options="actionOptions" :empty-text="t('common.no_results')">
			<template #prefix><Icon name="layers" :size="14" class="text-ink-gray-5" /></template>
		</Select>
		<Select v-model="actor" :aria-label="t('settings.activity.filter_actor')" :options="actorOptions" :empty-text="t('common.no_results')">
			<template #prefix><Icon name="user" :size="14" class="text-ink-gray-5" /></template>
		</Select>
		<!-- Figma 08.8 "Tanggal: 10 Des": a transparent native date input covers the chip. -->
		<label class="relative inline-flex h-7 cursor-pointer items-center gap-1.5 rounded bg-surface-gray-2 px-2 text-base text-ink-gray-7 hover:bg-surface-gray-3">
			<Icon name="calendar" :size="14" class="text-ink-gray-5" />
			<span>{{ t('settings.activity.filter_date') }}<template v-if="date">: <span class="font-medium text-ink-gray-8">{{ formatDate(date, { year: false }) }}</span></template></span>
			<input v-model="date" type="date" class="absolute inset-0 w-full cursor-pointer opacity-0" :aria-label="t('settings.activity.filter_date')" @click="($event.currentTarget as HTMLInputElement).showPicker?.()" />
		</label>
		<span class="flex-1"></span>
		<span v-if="rows && !more" class="text-p-sm text-ink-gray-5">{{ t('settings.activity.count', { n: rows.length }) }}</span>
	</div>

	<LoadError v-if="loadError" :code="loadError" @retry="fetchPage()" />
	<p v-else-if="!rows" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<div v-else-if="!rows.length" class="rounded-lg border border-outline-gray-2 bg-surface-base"><Empty icon="history" :title="t('settings.activity.empty')" /></div>
	<template v-else>
		<div class="rounded-lg border border-outline-gray-2 bg-surface-base">
			<List class="list-row-px-4" :columns="{ base: ['minmax(0,1fr)'], md: ['142px', '176px', '186px', 'minmax(0,1fr)'] }">
				<ListHeader class="max-md:!hidden">
					<ListHeaderCell>{{ t('settings.activity.col_time') }}</ListHeaderCell>
					<ListHeaderCell>{{ t('settings.activity.col_actor') }}</ListHeaderCell>
					<ListHeaderCell>{{ t('settings.activity.col_action') }}</ListHeaderCell>
					<ListHeaderCell>{{ t('settings.activity.col_details') }}</ListHeaderCell>
				</ListHeader>
				<ListRows :items="rows" v-slot="{ item: r }">
					<ListRow class="min-h-14 py-2">
						<ListCell class="whitespace-nowrap text-sm tabular-nums text-ink-gray-5 max-md:hidden">{{ when(r.at) }}</ListCell>
						<ListCell class="max-md:hidden">
							<span class="flex min-w-0 items-center gap-2 text-base text-ink-gray-8">
								<template v-if="r.actor_name"><Avatar :name="r.actor_name" size="xs" /><span class="truncate">{{ r.actor_name }}</span></template>
								<span v-else class="text-ink-gray-5">{{ t('settings.activity.system') }}</span>
							</span>
						</ListCell>
						<ListCell>
							<span class="flex min-w-0 items-start gap-2 text-base text-ink-gray-7">
								<Icon :name="icon(r.action)" class="mt-px text-ink-gray-5" />
								<span class="flex min-w-0 flex-col gap-0.5">
									<span>{{ label(r.action) }}</span>
									<!-- Phone: who, when and what under the action. -->
									<span class="text-sm text-ink-gray-5 md:hidden">{{ r.actor_name ?? t('settings.activity.system') }} · {{ when(r.at) }}</span>
									<span v-if="r.target_name || detail(r)" class="text-sm text-ink-gray-5 md:hidden">{{ [r.target_name, detail(r)].filter(Boolean).join(' · ') }}</span>
								</span>
							</span>
						</ListCell>
						<ListCell class="max-md:hidden">
							<span v-if="r.target_name || detail(r)" class="flex min-w-0 flex-col gap-0.5">
								<span v-if="r.target_name" class="text-base text-ink-gray-8">{{ r.target_name }}</span>
								<span v-if="detail(r)" class="text-sm text-ink-gray-5">{{ detail(r) }}</span>
							</span>
							<span v-else class="text-ink-gray-4">–</span>
						</ListCell>
					</ListRow>
				</ListRows>
			</List>
		</div>
		<div v-if="more" class="flex justify-center">
			<Button :disabled="loading" :label="t('common.load_more')" @click="fetchPage(rows.at(-1)?.id)" />
		</div>
	</template>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, Select } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import { ApiError, get, qs } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Empty, Icon, type IconName } from '#lib/components/index.js';
import { formatClock, formatDate, isoDate } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import { capitalize } from '#lib/settings/logic.js';
import type { AdminRow, LogRow } from '#lib/settings/types.js';

const PAGE = 50;
const GROUPS: Record<string, IconName> = {
	attendance: 'edit',
	request: 'inbox',
	payroll: 'send',
	employee: 'userPlus',
	document: 'file',
	warning: 'flag',
	schedule: 'calendar',
	shift: 'clock',
	announcement: 'megaphone',
	location: 'mapPin',
	settings: 'settings',
	admin: 'shield',
	account: 'key',
	backup: 'database',
	photos: 'trash',
	setup: 'building'
};

const rows = ref<LogRow[] | null>(null);
const more = ref(false);
const loading = ref(false);
const loadError = ref<string | null>(null);
// '' = no filter (the select shows the filter's name).
const action = ref<string | number | null>('');
const actor = ref<string | number | null>('');
const date = ref('');
const { data: people } = useGet<AdminRow[]>('/settings/admins');

const actionOptions = computed(() => [{ label: t('settings.activity.filter_action'), value: '' }, ...Object.keys(GROUPS).map((g) => ({ label: t(`settings.activity.group.${g}`), value: g }))]);
const actorOptions = computed(() => [{ label: t('settings.activity.filter_actor'), value: '' }, ...(people.value ?? []).map((p) => ({ label: p.name, value: p.id }))]);

let seq = 0;
async function fetchPage(before?: number) {
	const mine = ++seq;
	loading.value = true;
	loadError.value = null;
	try {
		const page = await get<LogRow[]>(`/activity${qs({ limit: PAGE, before_id: before, action: action.value, actor_id: actor.value, date: date.value })}`);
		if (mine !== seq) return;
		rows.value = before ? [...(rows.value ?? []), ...page] : page;
		more.value = page.length === PAGE;
	} catch (err) {
		if (mine === seq) loadError.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		if (mine === seq) loading.value = false;
	}
}
watch([action, actor, date], () => fetchPage(), { immediate: true });

function when(at: string): string {
	return `${formatDate(isoDate(new Date(at), session.tz), { year: false })} ${formatClock(at, session.tz)}`;
}
function label(a: string): string {
	const key = `activity_action.${a}`;
	const text = t(key);
	return text === key ? a : capitalize(text);
}
function icon(a: string): IconName {
	return GROUPS[a.split('.')[0]] ?? 'history';
}
function detail(r: LogRow): string {
	const d = r.details ?? {};
	if (r.action === 'settings.updated') {
		return Object.keys(d)
			.map((k) => {
				const key = `settings.setting_key.${k}`;
				const name = t(key);
				return name === key ? k : name;
			})
			.join(', ');
	}
	for (const k of ['name', 'business', 'position', 'title']) {
		if (typeof d[k] === 'string' && d[k] !== r.target_name) return d[k] as string;
	}
	if (typeof d.files === 'number') return t('settings.activity.files', { n: d.files });
	return '';
}
</script>
