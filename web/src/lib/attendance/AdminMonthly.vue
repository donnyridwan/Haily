<!-- 04.5 Monthly recap per employee, with totals and the spreadsheet download. -->
<template>
	<PageHeader :title="t('attendance.title')">
		<Button :href="exportUrl" download target="_self" :label="t('attendance.download')">
			<template #[iconSlot]><Icon name="download" :size="14" /></template>
		</Button>
	</PageHeader>
	<ListPage>
		<template #toolbar>
			<ViewSwitch current="monthly" />
			<StepNav
				:label="current ? formatMonth(current) : '…'"
				:prev-label="t('attendance.nav.prev_month')"
				:next-label="t('attendance.nav.next_month')"
				:next-disabled="current >= thisMonth"
				pick="month"
				:value="current"
				@prev="current && emit('nav', shiftMonth(current, -1))"
				@next="current && emit('nav', shiftMonth(current, 1))"
				@pick="(m) => emit('nav', m)"
			/>
		</template>
		<template #filters>
			<TextInput v-model="search" type="search" class="max-md:flex-1 md:w-56" :placeholder="t('attendance.monthly.search')" :aria-label="t('attendance.monthly.search')">
				<template #prefix><Icon name="search" :size="14" /></template>
			</TextInput>
			<LocationChip :locations="locations" :value="location" @change="(v) => emit('location', v)" />
		</template>

		<div v-if="error" class="p-4 md:p-5"><LoadError :code="error" @retry="reload" /></div>
		<p v-else-if="!data" class="p-4 text-p-sm text-ink-gray-5 md:p-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.rows.length" icon="users" :title="t('attendance.monthly.empty')" />
		<div v-else class="overflow-x-auto">
			<List :columns="columns" class="min-w-[880px] list-row-px-4 md:list-row-px-5">
				<ListHeader>
					<ListHeaderCell>{{ t('attendance.col.name') }}</ListHeaderCell>
					<ListHeaderCell v-for="c in cols" :key="c.key" class="justify-center text-center">{{ t(`attendance.monthly.${c.key}`) }}</ListHeaderCell>
				</ListHeader>
				<ListRow v-for="r in rows" :key="r.employee_id" class="h-12 hover:bg-surface-gray-1">
					<ListCell class="gap-2.5">
						<Avatar :name="r.name" :src="r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null" />
						<RouterLink :to="`/employees/${r.employee_id}`" class="truncate text-base text-ink-gray-8 hover:underline">{{ r.name }}</RouterLink>
					</ListCell>
					<ListCell v-for="c in cols" :key="c.key" class="justify-center">
						<Num :value="c.value(r.counts)" :fmt="c.fmt" />
					</ListCell>
				</ListRow>
				<ListRow class="h-12 bg-surface-gray-1">
					<ListCell class="text-base text-ink-gray-5">{{ t('attendance.monthly.total', { n: rows.length }) }}</ListCell>
					<ListCell v-for="(c, i) in cols" :key="c.key" class="justify-center font-medium">
						<Num :value="totals[i]" :fmt="c.fmt" />
					</ListCell>
				</ListRow>
			</List>
		</div>

		<template v-if="period" #footer>{{ period }}</template>
	</ListPage>
</template>

<script setup lang="ts">
import { computed, h, ref, type FunctionalComponent } from 'vue';
import { RouterLink } from 'vue-router';
import { Button, TextInput } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow } from 'frappe-ui/list';
import { qs } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Empty, Icon } from '#lib/components/index.js';
import { formatDuration, formatMonth, isoDate } from '#lib/format.js';
import { i18n, t } from '#lib/i18n/index.js';
import { ListPage } from '#lib/layout/index.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';
import LocationChip from './LocationChip.vue';
import StepNav from './StepNav.vue';
import ViewSwitch from './ViewSwitch.vue';
import { daysInMonth, shiftMonth } from './week.js';
import type { Counts, Location, Monthly } from './types.js';

const props = defineProps<{ month: string | null; location: string; locations: Location[]; tz: string }>();
const emit = defineEmits<{ nav: [month: string]; location: [value: string] }>();

const { data, error, reload } = useGet<Monthly>(() => `/attendance/monthly${qs({ month: props.month, location_id: props.location })}`);
const search = ref('');
// Phone header: icon-only button (the label becomes its aria-label).
const iconSlot = computed(() => (viewport.phone ? 'icon' : 'prefix'));

const cols: { key: string; value: (c: Counts) => number; fmt?: (n: number) => string }[] = [
	{ key: 'present', value: (c) => c.present + c.late },
	{ key: 'late', value: (c) => c.late },
	{ key: 'absent', value: (c) => c.absent },
	{ key: 'alfa', value: (c) => c.alfa },
	{ key: 'leave', value: (c) => c.leave },
	{ key: 'permit', value: (c) => c.permit },
	{ key: 'sick', value: (c) => c.sick },
	{ key: 'overtime', value: (c) => c.overtime_minutes, fmt: formatDuration }
];
const columns = ['minmax(180px,1fr)', ...cols.map(() => '80px')];

/** A count in monospace; zero is dimmed. */
const Num: FunctionalComponent<{ value: number; fmt?: (n: number) => string }> = (p) =>
	h('span', { class: ['font-mono text-sm tabular-nums', p.value ? 'text-ink-gray-8' : 'text-ink-gray-4'] }, p.fmt && p.value ? p.fmt(p.value) : String(p.value));

const current = computed(() => (data.value ? `${data.value.year}-${String(data.value.month).padStart(2, '0')}` : (props.month ?? '')));
const thisMonth = computed(() => isoDate(new Date(), props.tz).slice(0, 7));
const rows = computed(() => (data.value?.rows ?? []).filter((r) => r.name.toLowerCase().includes(search.value.trim().toLowerCase())));
const totals = computed(() => cols.map((c) => rows.value.reduce((sum, r) => sum + c.value(r.counts), 0)));
const period = computed(() => {
	const m = current.value;
	if (!m) return '';
	const running = m === thisMonth.value;
	const last = running ? Number(isoDate(new Date(), props.tz).slice(8, 10)) : daysInMonth(m);
	const mon = new Intl.DateTimeFormat(i18n.locale === 'id' ? 'id-ID' : 'en-GB', { month: 'short', timeZone: 'UTC' }).format(new Date(`${m}-15T12:00:00Z`)).replace('.', '');
	const workDays = Math.max(0, ...(data.value?.rows ?? []).map((r) => r.counts.scheduled));
	return t(running ? 'attendance.monthly.period_running' : 'attendance.monthly.period', { range: `1–${last} ${mon}`, n: workDays });
});
const exportUrl = computed(() => `/api/v1/attendance/export${qs({ month: current.value, location_id: props.location, lang: i18n.locale })}`);
</script>
