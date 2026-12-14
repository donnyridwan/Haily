<!--
  04.1 Daily recap (10.5 on phone): list view with the counters as filter chips, needs-attention
  group first, the record beside a narrow list on laptop (04.2) or in a dialog on phone,
  correct and alfa dialogs.
-->
<template>
	<PageHeader :title="t('attendance.title')" />
	<ListPage>
		<template #toolbar>
			<ViewSwitch current="daily" />
			<StepNav
				:label="current ? formatDate(current, { weekday: true }) : '…'"
				:prev-label="t('attendance.nav.prev_day')"
				:next-label="t('attendance.nav.next_day')"
				:next-disabled="!!data && current >= data.today"
				pick="date"
				:value="current"
				@prev="current && emit('nav', addDays(current, -1))"
				@next="current && emit('nav', addDays(current, 1))"
				@pick="(d) => emit('nav', d)"
			/>
		</template>
		<template #filters>
			<LocationChip :locations="locations" :value="location" @change="(v) => emit('location', v)" />
			<!-- Phone (Figma 10.5): no status/shift/corrected filters; the counter chips still filter. -->
			<template v-if="data && !viewport.phone">
				<Select v-model="filters.status" class="w-32" :aria-label="t('attendance.filter.status')" :options="statusOptions" :empty-text="t('common.no_results')">
					<template #prefix><Icon name="circleDash" :size="14" /></template>
				</Select>
				<Select v-model="filters.shift" class="w-32" :aria-label="t('attendance.filter.shift')" :options="shiftOptions" :empty-text="t('common.no_results')">
					<template #prefix><Icon name="layers" :size="14" /></template>
				</Select>
			</template>
		</template>

		<div v-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="reload" /></div>
		<p v-else-if="!data || !groups" class="p-4 text-p-sm text-ink-gray-5 md:p-5">{{ t('common.loading') }}</p>
		<template v-else>
			<div class="flex items-center gap-1.5 overflow-x-auto border-b border-outline-gray-1 px-4 py-2 md:gap-2 md:px-5" role="group" :aria-label="t('ui2_attendance.chips')">
				<button
					v-for="tile in tiles"
					:key="tile.key"
					type="button"
					:class="[chip(filters.tile === tile.key), tile.laptopOnly && 'max-md:hidden']"
					:aria-pressed="filters.tile === tile.key"
					@click="filters.tile = filters.tile === tile.key ? null : tile.key"
				>
					<i :class="['size-[7px] flex-none rounded-sm', tile.dot]"></i>
					<span class="max-md:hidden">{{ t(tile.label) }}</span>
					<span class="md:hidden">{{ t(tile.short) }}</span>
					<span class="font-semibold tabular-nums text-ink-gray-9">{{ tile.value }}</span>
					<span v-if="tile.small" class="text-ink-gray-5 max-md:hidden">{{ tile.small }}</span>
				</button>
				<span class="h-4 flex-none border-l border-outline-gray-2 max-md:hidden" aria-hidden="true"></span>
				<button
					type="button"
					:class="[chip(filters.corrected), 'max-md:hidden']"
					:aria-pressed="filters.corrected"
					@click="filters.corrected = !filters.corrected"
				>
					<Icon name="edit" :size="12" />{{ t('attendance.filter.corrected') }}
				</button>
			</div>

			<Empty v-if="!data.rows.length" icon="users" :title="t('attendance.empty.daily')" />
			<Empty v-else-if="!sections.length" icon="filter" :title="t('attendance.empty.filter')" />
			<div v-else :class="split && 'grid grid-cols-[400px_minmax(0,1fr)]'">
				<List :columns="columns" :class="['list-row-px-4 md:list-row-px-5', split ? 'list-gap-3 border-r border-outline-gray-1' : 'list-gap-4']">
					<ListHeader v-if="!viewport.phone">
						<ListHeaderCell>{{ t('attendance.col.name') }}</ListHeaderCell>
						<ListHeaderCell :class="wideOnly">{{ t('attendance.col.shift') }}</ListHeaderCell>
						<ListHeaderCell>{{ t('attendance.col.in') }}</ListHeaderCell>
						<ListHeaderCell :class="wideOnly">{{ t('attendance.col.out') }}</ListHeaderCell>
						<ListHeaderCell :class="wideOnly">{{ t('attendance.col.place') }}</ListHeaderCell>
						<ListHeaderCell>{{ t('attendance.col.status') }}</ListHeaderCell>
						<ListHeaderCell :class="wideOnly"><span class="sr-only">{{ t('attendance.col.actions') }}</span></ListHeaderCell>
					</ListHeader>
					<ListGroup v-for="g in sections" :key="g.key" :label="t(`attendance.group.${g.key}`)">
						<template #label>
							<button type="button" class="flex items-center gap-2 text-ink-gray-7" :aria-expanded="!collapsed[g.key]" @click="collapsed[g.key] = !collapsed[g.key]">
								<Icon :name="collapsed[g.key] ? 'chevronRight' : 'chevronDown'" :size="14" />
								<Icon :name="g.icon" :size="14" />{{ t(`attendance.group.${g.key}`) }}
								<span class="font-normal text-ink-gray-5">{{ g.rows.length }}</span>
							</button>
						</template>
						<template v-if="!collapsed[g.key]">
							<ListRow v-for="e in g.rows" :key="e.row.employee_id" :class="['min-h-14', selectedId === e.row.employee_id ? 'bg-surface-gray-3' : 'hover:bg-surface-gray-2']">
								<ListCell class="gap-2.5">
									<button
										type="button"
										class="absolute inset-0"
										:aria-label="e.row.name"
										:aria-current="selectedId === e.row.employee_id || undefined"
										@click="openPanel(e)"
									></button>
									<Avatar :name="e.row.name" :src="photo(e.row)" :size="viewport.phone ? 'lg' : 'md'" />
									<span class="flex min-w-0 flex-col">
										<span class="truncate text-base text-ink-gray-8">{{ e.row.name }}</span>
										<span v-if="split || viewport.phone" class="truncate text-sm text-ink-gray-5">{{ subText(e, !split) }}</span>
									</span>
								</ListCell>
								<ListCell :class="['text-base text-ink-gray-7', wideOnly]">
									<span class="truncate">{{ e.previous ? t('attendance.shift.prev', { name: planLabel(e.plan), date: formatDate(e.date, { year: false }) }) : planLabel(e.plan) }}</span>
								</ListCell>
								<ListCell :class="split ? '' : 'max-md:hidden'"><span v-if="e.record?.in_at" class="font-mono text-sm tabular-nums text-ink-gray-8">{{ formatClock(e.record.in_at, tz) }}</span><span v-else class="text-ink-gray-4">–</span></ListCell>
								<ListCell :class="wideOnly"><span v-if="e.record?.out_at" class="font-mono text-sm tabular-nums text-ink-gray-8">{{ formatClock(e.record.out_at, tz) }}</span><span v-else class="text-ink-gray-4">–</span></ListCell>
								<ListCell :class="['gap-1.5 text-base text-ink-gray-7', wideOnly]">
									<template v-if="place(e)">
										<Icon :name="place(e)!.icon" :size="14" :class="place(e)!.color" />
										<span class="truncate">{{ place(e)!.text }}</span>
									</template>
									<span v-else class="text-ink-gray-4">–</span>
								</ListCell>
								<ListCell class="justify-end md:justify-start"><StatusBadge :tone="statusOf(e).tone" :label="statusOf(e).label" /></ListCell>
								<ListCell :class="['justify-end', wideOnly]">
									<Dropdown class="relative" :options="menu(e)" align="end">
										<Button variant="ghost" :aria-label="t('attendance.menu.label', { name: e.row.name })">
											<template #icon><Icon name="more" /></template>
										</Button>
									</Dropdown>
								</ListCell>
								<ListCell class="text-ink-gray-5 md:hidden"><Icon name="chevronRight" :size="14" /></ListCell>
							</ListRow>
						</template>
					</ListGroup>
				</List>
				<RecordPanel
					v-if="split && panel"
					inline
					:entry="panel"
					:tz="tz"
					:today="data.today"
					:locations="locations"
					@correct="openCorrect(panel)"
					@alfa="(unmark) => panel && openAlfa(panel, unmark)"
					@close="panelOpen = false"
				/>
			</div>
		</template>

		<template v-if="data" #footer>
			<div class="flex items-center gap-3">
				<span class="flex-1">{{ shown === data.rows.length ? t('ui2_attendance.count', { n: shown }) : t('ui2_attendance.count_filtered', { n: shown, total: data.rows.length }) }}</span>
				<span class="max-md:hidden">{{ t('attendance.filter.sort_hint') }}</span>
			</div>
		</template>
	</ListPage>

	<Modal v-if="viewport.phone" v-model:open="panelOpen" size="2xl" :title="panel ? `${panel.row.name} · ${formatDate(panel.date, { weekday: true })}` : t('attendance.detail.title')">
		<RecordPanel
			v-if="panel"
			:entry="panel"
			:tz="tz"
			:today="data?.today ?? ''"
			:locations="locations"
			@correct="openCorrect(panel)"
			@alfa="(unmark) => panel && openAlfa(panel, unmark)"
		/>
	</Modal>
	<CorrectDialog v-model:open="correctOpen" :target="correctTarget" :tz="tz" @saved="reload" />
	<AlfaDialog v-model:open="alfaOpen" :target="alfaTarget" @saved="reload" />
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import { Button, Dropdown, Select } from 'frappe-ui';
import { List, ListCell, ListGroup, ListHeader, ListHeaderCell, ListRow } from 'frappe-ui/list';
import { qs } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Empty, Icon, Modal, StatusBadge, dayStatus, icons, type BadgeTone, type IconName } from '#lib/components/index.js';
import { addDays, formatClock, formatDate, formatHM } from '#lib/format.js';
import { i18n, t } from '#lib/i18n/index.js';
import { ListPage } from '#lib/layout/index.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';
import AlfaDialog, { type AlfaTarget } from './AlfaDialog.vue';
import CorrectDialog, { type CorrectTarget } from './CorrectDialog.vue';
import LocationChip from './LocationChip.vue';
import RecordPanel, { type PanelEntry } from './RecordPanel.vue';
import StepNav from './StepNav.vue';
import ViewSwitch from './ViewSwitch.vue';
import { formatMeters, placeState } from './clock.js';
import { groupRows, shiftKey, type Filters, type TileFilter } from './daily.js';
import { planLabel } from './week.js';
import type { Daily, DailyRow, Location } from './types.js';

const props = defineProps<{ date: string | null; location: string; locations: Location[]; tz: string }>();
const emit = defineEmits<{ nav: [date: string]; location: [value: string] }>();

const { data, error, reload } = useGet<Daily>(() => `/attendance/daily${qs({ date: props.date, location_id: props.location })}`);
const filters = reactive<Filters>({ tile: null, status: '', shift: '', corrected: false });
const collapsed = reactive<Record<string, boolean>>({});

const panelOpen = ref(false);
const panelId = ref<number | null>(null);
const correctOpen = ref(false);
const correctTarget = ref<CorrectTarget | null>(null);
const alfaOpen = ref(false);
const alfaTarget = ref<AlfaTarget | null>(null);

const current = computed(() => data.value?.date ?? props.date ?? '');
// A reload keeps the open record in step with the fresh rows.
const panel = computed(() => {
	const row = data.value?.rows.find((r) => r.employee_id === panelId.value);
	return row ? entryOf(row) : null;
});
// Laptop shows the record beside a narrow list (Figma 04.2); phone uses a dialog.
const split = computed(() => panelOpen.value && !!panel.value && !viewport.phone);
const selectedId = computed(() => (split.value ? panelId.value : null));
const wideOnly = computed(() => (split.value ? 'hidden' : 'max-md:hidden'));
watch(
	() => [props.date, props.location],
	() => (panelOpen.value = false)
);

const columns = computed(() => {
	const narrow = ['minmax(0,1fr)', '48px', '120px'];
	if (split.value) return { base: narrow, md: narrow };
	return { base: ['minmax(0,1fr)', 'auto', '14px'], md: ['minmax(0,1fr)', '106px', '60px', '60px', '216px', '166px', '28px'] };
});

const shown = computed(() => sections.value.reduce((n, s) => n + s.rows.length, 0));
const groups = computed(() => (data.value ? groupRows(data.value.rows, filters) : null));
const sections = computed(() => {
	const g = groups.value;
	if (!g) return [];
	const all: { key: string; icon: IconName; rows: DailyRow[] }[] = [
		{ key: 'attention', icon: 'flag', rows: g.attention },
		{ key: 'clocked_in', icon: 'circleCheck', rows: g.clockedIn },
		{ key: 'other', icon: 'calendar', rows: g.other }
	];
	return all.filter((s) => s.rows.length).map((s) => ({ ...s, rows: s.rows.map(entryOf) }));
});

const tiles = computed(() => {
	const s = data.value!.summary;
	const tile = (key: TileFilter, dot: string, label: string, short: string, value: number, small = '', laptopOnly = false) => ({ key, dot, label, short, value, small, laptopOnly });
	return [
		tile('clocked_in', 'bg-surface-green-6', 'attendance.tile.clocked_in', 'attendance.tile.short_in', s.clocked_in, t('attendance.tile.total', { n: s.total })),
		tile('late', 'bg-surface-amber-6', 'attendance.tile.late', 'attendance.tile.short_late', s.late),
		tile('not_in', 'bg-surface-red-6', 'attendance.tile.not_in', 'attendance.tile.short_not_in', s.not_in),
		tile('missing_out', 'bg-surface-blue-6', 'attendance.tile.missing_out', 'attendance.tile.missing_out', s.missing_out_yesterday, t('attendance.tile.yesterday'), true),
		tile('flagged', 'bg-surface-gray-6', 'attendance.tile.attention', 'attendance.tile.short_flagged', s.flagged, t('attendance.tile.flagged'))
	];
});

/** A filter chip of the summary strip; pressed chips get a stronger surface. */
const chip = (on: boolean) => [
	'inline-flex h-7 flex-none items-center gap-1.5 rounded-full border px-2.5 text-sm',
	on ? 'border-outline-gray-4 bg-surface-gray-3 text-ink-gray-9' : 'border-outline-gray-2 text-ink-gray-7 hover:bg-surface-gray-1'
];

const statusOptions = computed(() => [
	{ value: '', label: t('attendance.filter.status') },
	...[...new Set((data.value?.rows ?? []).map((r) => r.status))].map((s) => ({ value: s, label: t(dayStatus(s).key) }))
]);
const shiftOptions = computed(() => {
	const m = new Map<string, string>();
	for (const r of data.value?.rows ?? []) m.set(shiftKey(r), planLabel(r.plan));
	return [{ value: '', label: t('attendance.filter.shift') }, ...[...m].map(([value, label]) => ({ value, label }))];
});

const photo = (r: DailyRow) => (r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null);

/** A row shows yesterday's open record when the employee hasn't clocked in today. */
function entryOf(row: DailyRow): PanelEntry {
	const prev = !!row.previous && !row.record?.in_at;
	return {
		row,
		date: prev ? addDays(current.value, -1) : current.value,
		record: prev ? row.previous!.record : row.record,
		plan: prev ? row.previous!.plan : row.plan,
		status: row.status,
		previous: prev
	};
}

function statusOf(e: PanelEntry): { tone: BadgeTone; label: string } {
	let s: { tone: BadgeTone; label: string };
	if (e.previous) s = { tone: 'blue', label: t('attendance.not_out_yet') };
	else if (e.row.missing_out) s = { tone: 'blue', label: t('status.not_clocked_out') };
	else if (e.status === 'not_yet' || e.status === 'absent') s = { tone: 'red', label: t('attendance.tile.not_in') };
	else {
		const d = dayStatus(e.status);
		s = { tone: d.tone, label: t(d.key) };
	}
	if (e.record?.corrected) s.label = t('attendance.status_corrected', { status: s.label });
	return s;
}

/** Where the employee clocked in, for the place column. */
function place(e: PanelEntry): { icon: IconName; color: string; text: string } | null {
	const rec = e.record;
	const ps = placeState(rec?.in_at ?? null, rec?.in_flags ?? '', rec?.in_lat ?? null);
	const dist = formatMeters(rec?.in_distance_m, i18n.locale);
	if (e.previous) return { icon: 'clock', color: 'text-ink-gray-5', text: t('attendance.place.missing_out_prev') };
	if (ps === 'ok') return { icon: 'mapPin', color: 'text-ink-gray-5', text: t('attendance.place.ok', { place: e.row.location_name, distance: dist }) };
	if (ps === 'outside') return { icon: 'mapPin', color: 'text-ink-amber-6', text: t('attendance.place.outside', { distance: dist }) };
	if (ps === 'none') return { icon: 'mapPinOff', color: 'text-ink-red-6', text: t('attendance.place.none') };
	if (e.status === 'not_yet' || e.status === 'absent') return { icon: 'mapPin', color: 'text-ink-gray-5', text: t('attendance.place.not_clocked') };
	return null;
}

/** One-line summary for the phone list (10.5); without the time for the split list (04.2). */
function subText(e: PanelEntry, withTime: boolean): string {
	if (e.previous) return t('attendance.place.missing_out_prev');
	const rec = e.record;
	if (rec?.in_at) {
		const where = place(e)!.text;
		return withTime ? `${formatClock(rec.in_at, props.tz)} · ${where}` : where;
	}
	const start = e.plan.schedule ? ` ${formatHM(e.plan.schedule.start_min)}` : '';
	if (e.status === 'not_yet' || e.status === 'absent')
		return withTime ? `${t('attendance.place.not_clocked')} · ${planLabel(e.plan)}${start}` : t('attendance.place.not_clocked');
	return planLabel(e.plan);
}

const canMark = (e: PanelEntry) => !e.previous && !e.record?.in_at && !e.record?.unexcused && (e.status === 'absent' || e.status === 'not_yet');
function menu(e: PanelEntry) {
	return [
		{ label: t('attendance.menu.detail'), icon: icons.eye, onClick: () => openPanel(e) },
		{ label: t('attendance.menu.correct'), icon: icons.edit, onClick: () => openCorrect(e) },
		...(canMark(e)
			? [{ label: t('attendance.menu.mark_alfa'), icon: icons.flag, theme: 'red' as const, onClick: () => openAlfa(e, false) }]
			: e.record?.unexcused
				? [{ label: t('attendance.menu.unmark_alfa'), icon: icons.flag, onClick: () => openAlfa(e, true) }]
				: [])
	];
}

function openPanel(e: PanelEntry) {
	panelId.value = e.row.employee_id;
	panelOpen.value = true;
}
function openCorrect(e: PanelEntry) {
	correctTarget.value = { employee_id: e.row.employee_id, name: e.row.name, date: e.date, plan: e.plan, record: e.record };
	correctOpen.value = true;
}
function openAlfa(e: PanelEntry, unmark: boolean) {
	alfaTarget.value = { employee_id: e.row.employee_id, name: e.row.name, date: e.date, unmark };
	alfaOpen.value = true;
}

// Escape closes the laptop pane (dialogs handle their own Escape).
function onKey(e: KeyboardEvent) {
	if (e.key === 'Escape' && split.value && !correctOpen.value && !alfaOpen.value) panelOpen.value = false;
}
onMounted(() => window.addEventListener('keydown', onKey));
onBeforeUnmount(() => window.removeEventListener('keydown', onKey));
</script>
