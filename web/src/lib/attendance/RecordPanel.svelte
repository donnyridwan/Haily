<!-- 04.2 One employee's day: right-hand pane beside the list on laptop (inline), side panel on phone. -->
<script lang="ts">
	import { get } from '#lib/api/client.js';
	import { Avatar, Badge, Button, Dialog, Icon, MapView, dayStatus } from '#lib/components/index.js';
	import { formatClock, formatDate, formatHM } from '#lib/format.js';
	import { i18n, t } from '#lib/i18n/index.svelte.js';
	import PhotoThumb from './PhotoThumb.svelte';
	import { flagList, formatMeters } from './clock.js';
	import { hours } from './week.js';
	import type { AttendanceRecord, DailyRow, DayStatus, Location, Plan, RecordDetail } from './types.js';

	export type PanelEntry = { row: DailyRow; date: string; record: AttendanceRecord | null; plan: Plan; status: DayStatus; previous: boolean };

	let {
		open = $bindable(false),
		entry,
		tz,
		today,
		locations,
		oncorrect,
		onalfa,
		inline = false,
		onclose
	}: {
		open?: boolean;
		entry: PanelEntry | null;
		tz: string;
		today: string;
		locations: Location[];
		oncorrect: () => void;
		onalfa: (unmark: boolean) => void;
		inline?: boolean;
		onclose?: () => void;
	} = $props();

	let detail = $state<RecordDetail | null>(null);
	$effect(() => {
		detail = null;
		const id = entry?.record?.id;
		if ((open || inline) && id) get<RecordDetail>(`/attendance/records/${id}`).then((d) => (detail = d)).catch(() => (detail = null));
	});

	const rec = $derived(detail?.record ?? entry?.record ?? null);
	const loc = $derived(detail?.location ?? locations.find((l) => l.id === entry?.row.location_id) ?? null);
	const status = $derived.by(() => {
		if (!entry) return null;
		if (entry.previous) return { tone: 'blue' as const, label: t('attendance.not_out_yet') };
		if (entry.status === 'late' && rec) return { tone: 'yellow' as const, label: t('attendance.detail.late_n', { n: rec.late_minutes }) };
		const s = dayStatus(entry.status);
		return { tone: s.tone, label: t(s.key) };
	});
	const flags = $derived([...new Set([...flagList(rec?.in_flags), ...flagList(rec?.out_flags)])]);
	const shiftText = $derived.by(() => {
		if (!entry) return '';
		const p = entry.plan;
		if (p.kind === 'off' || p.kind === 'holiday') return p.holiday ?? t('attendance.shift.off');
		const name = p.kind === 'shift' ? (p.shift_name ?? '') : t('attendance.shift.default');
		return `${name} ${hours(p.schedule, i18n.locale)}`;
	});
	const canMark = $derived(!!entry && !rec?.in_at && !rec?.unexcused && entry.date <= today && (entry.status === 'absent' || entry.status === 'not_yet'));
	const timeText = (at: string | null, sched: number | null | undefined) =>
		!at ? '–' : sched !== null && sched !== undefined ? t('attendance.detail.time_sched', { time: formatClock(at, tz), sched: formatHM(sched) }) : t('attendance.detail.time_value', { time: formatClock(at, tz) });
	const placeText = (lat: number | null, dist: number | null, fl: string) => {
		if (lat === null || flagList(fl).includes('no_location')) return t('attendance.place.none');
		if (!loc || dist === null) return '–';
		return t('attendance.detail.place_value', { distance: formatMeters(dist, i18n.locale), place: loc.name, radius: `${loc.radius_m} m` });
	};
</script>

{#snippet who(e: PanelEntry)}
	<Avatar name={e.row.name} src={e.row.has_photo ? `/api/v1/employees/${e.row.employee_id}/photo` : null} size={32} />
	<span class="who">
		<span class="medium ellipsis">{e.row.name}{e.row.position ? ` · ${e.row.position}` : ''}</span>
		<span class="hint ellipsis">{t('attendance.detail.sub', { place: e.row.location_name, shift: shiftText })}</span>
	</span>
{/snippet}

{#snippet actions(e: PanelEntry)}
	<Button variant="secondary" size="md" icon="user" href="/employees/{e.row.employee_id}">{t('attendance.detail.profile')}</Button>
	<Button size="md" icon="edit" onclick={oncorrect}>{t('attendance.menu.correct')}</Button>
	{#if canMark}
		<Button variant="danger" size="md" icon="flag" onclick={() => onalfa(false)}>{t('attendance.menu.mark_alfa')}</Button>
	{:else if rec?.unexcused}
		<Button variant="secondary" size="md" icon="flag" onclick={() => onalfa(true)}>{t('attendance.menu.unmark_alfa')}</Button>
	{/if}
{/snippet}

{#snippet body()}
	<div class="status">
		{#if status}<Badge tone={status.tone} label={status.label} />{/if}
		{#if rec?.corrected}<Badge tone="gray" label={t('attendance.filter.corrected')} />{/if}
		{#if rec && rec.early_minutes > 0}<Badge tone="yellow" label={t('attendance.detail.early_n', { n: rec.early_minutes })} />{/if}
		{#each flags as f (f)}
			<Badge tone={f === 'no_location' || f === 'mock' ? 'red' : 'yellow'} label={f === 'outside' ? t('attendance.place.outside_short') : t(`flag.${f}`)} />
		{/each}
		<span class="spacer"></span>
		{#if rec?.in_at}
			<span class="hint">{rec.out_at ? t('attendance.detail.out_at', { time: formatClock(rec.out_at, tz) }) : t('attendance.detail.out_none')}</span>
		{/if}
	</div>

	{#if rec?.in_at}
		<div class="evidence">
			<div class="photos">
				<PhotoThumb src="/api/v1/attendance/records/{rec.id}/photo/in" has={rec.has_in_photo} alt={t('attendance.detail.selfie_in', { time: formatClock(rec.in_at, tz) })} width={inline ? 210 : '100%'} height={inline ? 250 : 220}>
					<span class="caption">{t('attendance.detail.selfie_in', { time: formatClock(rec.in_at, tz) })}</span>
				</PhotoThumb>
				{#if rec.out_at}
					<PhotoThumb src="/api/v1/attendance/records/{rec.id}/photo/out" has={rec.has_out_photo} alt={t('attendance.detail.selfie_out', { time: formatClock(rec.out_at, tz) })} width={inline ? 210 : '100%'} height={inline ? 250 : 220}>
						<span class="caption">{t('attendance.detail.selfie_out', { time: formatClock(rec.out_at, tz) })}</span>
					</PhotoThumb>
				{/if}
			</div>
			{#if loc && loc.lat !== null && loc.lng !== null && rec.in_lat !== null && rec.in_lng !== null}
				<div class="map">
					<MapView
						lat={loc.lat}
						lng={loc.lng}
						radius={loc.radius_m}
						height={inline ? 250 : 200}
						zoom={(rec.in_distance_m ?? 0) > 250 ? 15 : 16}
						pins={[
							{ lat: rec.in_lat, lng: rec.in_lng, tone: flagList(rec.in_flags).includes('outside') ? 'red' : 'green' },
							...(rec.out_lat !== null && rec.out_lng !== null ? [{ lat: rec.out_lat, lng: rec.out_lng, tone: 'blue' as const }] : [])
						]}
					/>
					{#if rec.in_distance_m !== null}
						<span class="caption map-label"><i data-out={flagList(rec.in_flags).includes('outside')}></i>{t('attendance.detail.map_label', { distance: formatMeters(rec.in_distance_m, i18n.locale), place: loc.name })}</span>
					{/if}
				</div>
			{/if}
		</div>
		<dl class="kv">
			<dt>{t('attendance.detail.in_time')}</dt>
			<dd>{timeText(rec.in_at, rec.sched_start_min)}</dd>
			<dt>{t('attendance.detail.place')}</dt>
			<dd>{placeText(rec.in_lat, rec.in_distance_m, rec.in_flags)}</dd>
			<dt>{t('attendance.detail.accuracy')}</dt>
			<dd>{rec.in_accuracy_m !== null ? formatMeters(rec.in_accuracy_m, i18n.locale) : '–'}</dd>
			<dt>{t('attendance.detail.out_time')}</dt>
			<dd>{timeText(rec.out_at, rec.sched_end_min)}</dd>
			{#if rec.out_at}
				<dt>{t('attendance.detail.place_out')}</dt>
				<dd>{placeText(rec.out_lat, rec.out_distance_m, rec.out_flags)}</dd>
			{/if}
			{#if rec.in_note}
				<dt>{t('attendance.detail.note_in')}</dt>
				<dd>{rec.in_note}</dd>
			{/if}
			{#if rec.out_note}
				<dt>{t('attendance.detail.note_out')}</dt>
				<dd>{rec.out_note}</dd>
			{/if}
		</dl>
	{:else}
		<p class="hint">{t('attendance.detail.no_record')}</p>
	{/if}

	{#if detail?.corrections.length}
		<section class="stack corrections">
			<h3 class="card-title">{t('attendance.detail.corrections')}</h3>
			<ul class="list card">
				{#each detail.corrections as c (c.id)}
					<li class="corr">
						<span class="small muted">{t('attendance.detail.correction_by', { name: c.by_name ?? '–', date: `${formatDate(c.at.slice(0, 10))} ${formatClock(c.at, tz)}` })}</span>
						<span>{c.reason || '–'}</span>
					</li>
				{/each}
			</ul>
		</section>
	{/if}
{/snippet}

{#if inline}
	{#if entry}
		<section class="pane" aria-label={`${entry.row.name} · ${formatDate(entry.date, { weekday: true })}`}>
			<header class="pane-head">
				{@render who(entry)}
				<span class="spacer"></span>
				{@render actions(entry)}
				<Button variant="ghost" size="md" icon="x" aria-label={t('common.close')} onclick={onclose} />
			</header>
			<div class="pane-body">{@render body()}</div>
		</section>
	{/if}
{:else}
	<Dialog bind:open title={entry ? `${entry.row.name} · ${formatDate(entry.date, { weekday: true })}` : t('attendance.detail.title')} panel width={560}>
		{#if entry}
			<div class="head">{@render who(entry)}</div>
			<div class="row actions">{@render actions(entry)}</div>
			{@render body()}
		{/if}
	</Dialog>
{/if}

<style>
	.head {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.who {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.actions {
		flex-wrap: wrap;
	}
	.status {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.evidence {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.map {
		position: relative;
		min-width: 0;
	}
	.caption.map-label {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		top: 10px;
		left: 10px;
		bottom: auto;
		border: 1px solid var(--border-default);
	}
	.map-label i {
		width: 7px;
		height: 7px;
		border-radius: 2px;
		background: var(--status-green-text);
	}
	.map-label i[data-out='true'] {
		background: var(--status-red-text);
	}
	/* Laptop pane (Figma 04.2): 64px header, 24px body, selfie 210×250 beside the map. */
	.pane {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.pane-head {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 64px;
		padding: 0 24px;
		border-bottom: 1px solid var(--border-default);
	}
	.pane-body {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 20px 24px 24px;
	}
	.pane .evidence {
		flex-direction: row;
	}
	.pane .photos {
		display: flex;
	}
	.pane .map {
		flex: 1;
	}
	.pane .kv {
		grid-template-columns: 150px 1fr;
		gap: 10px 16px;
	}
	.photos {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}
	.caption {
		position: absolute;
		left: 8px;
		bottom: 8px;
		padding: 4px 8px;
		border-radius: 6px;
		background: var(--bg-surface);
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
	}
	.corr {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 10px 12px;
	}
	.corrections {
		gap: 8px;
	}
</style>
