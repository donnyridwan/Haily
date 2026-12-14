<!-- 04.6 Weekly shift schedule grid. Click a cell to pick a shift; every change saves at once. -->
<script lang="ts">
	import { ApiError, get, post, put, qs } from '#lib/api/client.js';
	import { Avatar, Button, Dialog, Empty, Icon, toast } from '#lib/components/index.js';
	import { addDays, formatDate, formatRange, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import LocationChip from './LocationChip.svelte';
	import ShiftsDialog from './ShiftsDialog.svelte';
	import StepNav from './StepNav.svelte';
	import ViewSwitch from './ViewSwitch.svelte';
	import { hours, swatch, weekday } from './week.js';
	import type { Location, Plan, Shift, Week, WeekRow } from './types.js';

	let {
		week,
		location,
		locations,
		tz,
		onnav,
		onlocation
	}: { week: string | null; location: string; locations: Location[]; tz: string; onnav: (start: string) => void; onlocation: (v: string) => void } = $props();

	let data = $state<Week | null>(null);
	let shifts = $state<Shift[]>([]);
	let error = $state<string | null>(null);
	let saving = $state(0);
	let pick = $state<{ row: WeekRow; index: number } | null>(null);
	let pickOpen = $state(false);
	let copyOpen = $state(false);
	let shiftsOpen = $state(false);
	let busy = $state(false);

	async function load() {
		error = null;
		try {
			const [w, s] = await Promise.all([get<Week>(`/schedule${qs({ start: week, location_id: location })}`), get<Shift[]>('/shifts')]);
			data = w;
			shifts = s;
		} catch (e) {
			error = e instanceof ApiError ? e.code : 'unknown';
		}
	}
	$effect(() => {
		void week;
		void location;
		data = null;
		load();
	});

	const start = $derived(data?.start ?? week ?? '');
	const todayIso = $derived(isoDate(new Date(), tz));
	const ids = $derived(shifts.map((s) => s.id));

	function label(p: Plan) {
		if (p.kind === 'off' || p.kind === 'holiday') return p.holiday ?? t('attendance.schedule.off');
		return p.kind === 'shift' ? (p.shift_name ?? '') : t('attendance.schedule.default');
	}

	/** Legend shows whole hours short, as in Figma ("Pagi 08–17"). */
	const pad = (m: number) => String(Math.floor(m / 60) % 24).padStart(2, '0');
	const legendHours = (s: { start_min: number; end_min: number }) =>
		s.start_min % 60 === 0 && s.end_min % 60 === 0 ? `${pad(s.start_min)}–${pad(s.end_min)}` : hours(s, i18n.locale);

	function openPick(row: WeekRow, index: number) {
		pick = { row, index };
		pickOpen = true;
	}

	async function choose(value: 'default' | 'off' | number) {
		if (!pick || !data) return;
		const { row, index } = pick;
		const date = data.dates[index];
		pickOpen = false;
		const s = typeof value === 'number' ? shifts.find((x) => x.id === value) : null;
		// Show the choice at once; the reload below brings the exact hours.
		row.days[index] = s
			? { kind: 'shift', shift_id: s.id, shift_name: s.name, schedule: { start_min: s.start_min, end_min: s.end_min } }
			: { kind: value === 'off' ? 'off' : 'default', shift_id: null, shift_name: null, schedule: null };
		saving++;
		try {
			await put('/schedule', { cells: [{ employee_id: row.employee_id, work_date: date, value }] });
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : 'unknown'), 'error');
		} finally {
			saving--;
			if (!saving) load();
		}
	}

	async function copyWeek() {
		busy = true;
		try {
			const r = await post<{ copied: number }>('/schedule/copy', { start });
			toast.show(t('attendance.schedule.copied', { n: r.copied }), 'ok');
			copyOpen = false;
			load();
		} catch (e) {
			toast.show(tError(e instanceof ApiError ? e.code : 'unknown'), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<ViewSwitch current="schedule">
	<StepNav
		label={start ? formatRange(start, addDays(start, 6)) : '…'}
		prevLabel={t('attendance.nav.prev_week')}
		nextLabel={t('attendance.nav.next_week')}
		onprev={() => start && onnav(addDays(start, -7))}
		onnext={() => start && onnav(addDays(start, 7))}
		pick="date"
		value={start}
		onpick={onnav}
	/>
	<Button variant="secondary" size="md" icon="repeat" onclick={() => (copyOpen = true)} disabled={!data}>{t('attendance.copy_week')}</Button>
	<Button variant="secondary" size="md" icon="settings" onclick={() => (shiftsOpen = true)}>{t('attendance.manage_shifts')}</Button>
</ViewSwitch>

<div class="legend">
	<LocationChip {locations} value={location} onchange={onlocation} />
	<span class="spacer"></span>
	{#each shifts as s (s.id)}
		<span class="item"><span class="sw" style:background={swatch({ kind: 'shift', shift_id: s.id }, ids)}></span>{s.name} {legendHours(s)}</span>
	{/each}
	<span class="item"><span class="sw" style:background="var(--bg-muted)"></span>{t('attendance.schedule.off')}</span>
</div>

{#if error}
	<div class="content">
		<div class="note" data-tone="red" role="alert">
			<Icon name="alert" size={16} /><span class="spacer">{tError(error)}</span><Button variant="secondary" onclick={load}>{t('common.retry')}</Button>
		</div>
	</div>
{:else if !data}
	<p class="content hint">{t('common.loading')}</p>
{:else if !data.rows.length}
	<Empty icon="users" title={t('attendance.schedule.empty')} />
{:else}
	{#if !shifts.length}
		<div class="content"><div class="note"><Icon name="info" size={16} /><span>{t('attendance.schedule.no_shifts')}</span></div></div>
	{/if}
	<div class="scroll">
		<table class="grid">
			<thead>
				<tr>
					<th class="name-col">{t('attendance.schedule.employees')}</th>
					{#each data.dates as d (d)}
						<th><span class="day" class:today={d === todayIso}>{t(`weekday_short.${weekday(d)}`)} {Number(d.slice(8, 10))}</span></th>
					{/each}
					<th class="edge" aria-hidden="true"></th>
				</tr>
			</thead>
			<tbody>
				{#each data.rows as row (row.employee_id)}
					<tr>
						<td class="name-col">
							<span class="row">
								<Avatar name={row.name} src={row.has_photo ? `/api/v1/employees/${row.employee_id}/photo` : null} size={24} />
								<span class="ellipsis">{row.name}</span>
							</span>
						</td>
						{#each row.days as plan, i (data.dates[i])}
							<td>
								<button
									type="button"
									class="cell"
									data-kind={plan.kind}
									style:background={swatch(plan, ids)}
									aria-label={t('attendance.schedule.cell', { name: row.name, date: formatDate(data.dates[i], { weekday: true }), value: `${label(plan)} ${hours(plan.schedule, i18n.locale)}` })}
									onclick={() => openPick(row, i)}
								>
									<span class="cell-name">{label(plan)}</span>
									{#if plan.kind !== 'off' && plan.schedule}<span class="cell-hours">{hours(plan.schedule, i18n.locale)}</span>{/if}
								</button>
							</td>
						{/each}
						<td class="edge" aria-hidden="true"></td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
	<div class="footer">
		{#if saving}
			<span class="hint">{t('attendance.schedule.saving')}</span>
		{:else}
			<Icon name="circleCheck" size={14} /><span class="hint">{t('attendance.schedule.autosave')}</span>
		{/if}
	</div>
{/if}

<Dialog bind:open={pickOpen} title={pick && data ? t('attendance.schedule.pick', { name: pick.row.name, date: formatDate(data.dates[pick.index], { weekday: true }) }) : ''} width={400}>
	{#if pick}
		{@const cur = pick.row.days[pick.index]}
		<div class="options" role="listbox" aria-label={t('attendance.filter.shift')}>
			{#each shifts as s (s.id)}
				<button type="button" role="option" aria-selected={cur.kind === 'shift' && cur.shift_id === s.id} class="opt" onclick={() => choose(s.id)}>
					<span class="sw" style:background={swatch({ kind: 'shift', shift_id: s.id }, ids)}></span>
					<span class="medium spacer">{s.name}</span>
					<span class="mono">{hours(s, i18n.locale)}</span>
				</button>
			{/each}
			<button type="button" role="option" aria-selected={cur.kind === 'off'} class="opt" onclick={() => choose('off')}>
				<span class="sw" style:background="var(--bg-muted)"></span><span class="medium spacer">{t('attendance.schedule.off')}</span>
			</button>
			<button type="button" role="option" aria-selected={cur.kind === 'default'} class="opt" onclick={() => choose('default')}>
				<span class="sw" style:background="var(--bg-subtle)"></span><span class="medium spacer">{t('attendance.schedule.default_option')}</span>
			</button>
		</div>
	{/if}
</Dialog>

<Dialog bind:open={copyOpen} title={t('attendance.schedule.copy_title')} width={420}>
	<p>{t('attendance.schedule.copy_text', { range: start ? formatRange(start, addDays(start, 6)) : '' })}</p>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (copyOpen = false)}>{t('common.cancel')}</Button>
		<Button size="md" icon="repeat" disabled={busy} onclick={copyWeek}>{t('attendance.schedule.copy_confirm')}</Button>
	{/snippet}
</Dialog>

<ShiftsDialog bind:open={shiftsOpen} {shifts} onchange={load} />

<style>
	.legend {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px 14px;
		min-height: 52px;
		padding: 8px 20px;
		border-bottom: 1px solid var(--border-default);
	}
	.item {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-13);
		color: var(--text-body);
	}
	.sw {
		width: 10px;
		height: 10px;
		border-radius: 3px;
		border: 1px solid var(--border-default);
		flex: none;
	}
	.scroll {
		overflow-x: auto;
	}
	/* Figma 04.6: cells end 20px from the edge; row rules run full width. */
	.grid .edge {
		width: 16px;
		padding: 0;
	}
	.grid {
		width: 100%;
		min-width: 900px;
		border-collapse: collapse;
		table-layout: fixed;
	}
	.grid th {
		height: 40px;
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
		border-bottom: 1px solid var(--border-subtle);
		padding: 0 4px;
	}
	.grid td {
		height: 58px;
		padding: 0 4px;
		border-bottom: 1px solid var(--border-subtle);
	}
	.name-col {
		width: 214px;
		text-align: left;
		padding-left: 20px !important;
	}
	.day {
		display: block;
		height: 26px;
		line-height: 26px;
		border-radius: 6px;
		font-size: var(--text-13);
	}
	.day.today {
		background: var(--bg-muted);
		color: var(--text-primary);
		font-weight: var(--weight-medium);
	}
	.cell {
		width: 100%;
		height: 42px;
		padding: 5px 8px;
		border: 0;
		border-radius: 7px;
		display: flex;
		flex-direction: column;
		justify-content: center;
		align-items: flex-start;
		text-align: left;
		cursor: pointer;
		color: var(--text-primary);
		overflow: hidden;
	}
	.cell:hover,
	.cell:focus-visible {
		outline: 2px solid var(--icon-primary);
		outline-offset: -2px;
	}
	.cell-name {
		display: block;
		line-height: 18px;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		max-width: 100%;
	}
	.cell[data-kind='off'] .cell-name,
	.cell[data-kind='default'] .cell-name {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.cell-hours {
		display: block;
		line-height: 14px;
		font-family: var(--font-mono);
		font-size: 10px;
		color: var(--text-body);
	}
	.footer {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 44px;
		padding: 0 20px;
		color: var(--status-green-text);
	}
	.options {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.opt {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 44px;
		padding: 0 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--text-primary);
		cursor: pointer;
		text-align: left;
	}
	.opt[aria-selected='true'] {
		border-color: var(--icon-primary);
	}
	.opt .sw {
		width: 12px;
		height: 12px;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-body);
	}
	@media (max-width: 760px) {
		.legend,
		.footer {
			padding-left: 16px;
			padding-right: 16px;
		}
		.name-col {
			width: 150px;
			padding-left: 16px !important;
		}
	}
</style>
