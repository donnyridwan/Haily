<!-- 04.1 Daily recap (10.5 on phone): counters, filters, needs-attention group first, detail panel, dialogs. -->
<script lang="ts">
	import { MediaQuery } from 'svelte/reactivity';
	import { ApiError, get, qs } from '#lib/api/client.js';
	import { Avatar, Badge, Button, Empty, Icon, dayStatus } from '#lib/components/index.js';
	import type { BadgeTone } from '#lib/components/Badge.svelte';
	import { addDays, formatClock, formatDate, formatHM } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import AlfaDialog, { type AlfaTarget } from './AlfaDialog.svelte';
	import CorrectDialog, { type CorrectTarget } from './CorrectDialog.svelte';
	import LocationChip from './LocationChip.svelte';
	import RecordPanel, { type PanelEntry } from './RecordPanel.svelte';
	import StepNav from './StepNav.svelte';
	import ViewSwitch from './ViewSwitch.svelte';
	import { formatMeters, placeState } from './clock.js';
	import { groupRows, shiftKey, type Filters, type TileFilter } from './daily.js';
	import type { Daily, DailyRow, Location } from './types.js';

	let {
		date,
		location,
		locations,
		tz,
		onnav,
		onlocation
	}: { date: string | null; location: string; locations: Location[]; tz: string; onnav: (date: string) => void; onlocation: (v: string) => void } = $props();

	let data = $state<Daily | null>(null);
	let error = $state<string | null>(null);
	let filters = $state<Filters>({ tile: null, status: '', shift: '', corrected: false });
	let menuFor = $state<number | null>(null);
	let collapsed = $state<Record<string, boolean>>({});
	// Laptop shows the record beside a narrow list (Figma 04.2); phone uses the side panel.
	const wide = new MediaQuery('min-width: 761px');

	let panelOpen = $state(false);
	let panel = $state<PanelEntry | null>(null);
	let correctOpen = $state(false);
	let correctTarget = $state<CorrectTarget | null>(null);
	let alfaOpen = $state(false);
	let alfaTarget = $state<AlfaTarget | null>(null);

	async function load() {
		error = null;
		try {
			data = await get<Daily>(`/attendance/daily${qs({ date, location_id: location })}`);
			if (panel) {
				const row = data.rows.find((r) => r.employee_id === panel?.row.employee_id);
				panel = row ? entryOf(row) : null;
			}
		} catch (e) {
			error = e instanceof ApiError ? e.code : 'unknown';
		}
	}
	$effect(() => {
		void date;
		void location;
		data = null;
		load();
	});

	const current = $derived(data?.date ?? date ?? '');
	const groups = $derived(data ? groupRows(data.rows, filters) : null);
	const split = $derived(panelOpen && !!panel && wide.current);
	const firstGroup = $derived(groups ? [groups.attention, groups.clockedIn, groups.other].findIndex((g) => g.length) : 0);
	const statuses = $derived([...new Set((data?.rows ?? []).map((r) => r.status))]);
	const shifts = $derived.by(() => {
		const m = new Map<string, string>();
		for (const r of data?.rows ?? []) m.set(shiftKey(r), shiftName(r.plan));
		return [...m.entries()];
	});

	/** A row shows yesterday's open record when the employee hasn't clocked in today. */
	function entryOf(row: DailyRow): PanelEntry {
		const prev = !!row.previous && !row.record?.in_at;
		return {
			row,
			date: prev ? addDays(current, -1) : current,
			record: prev ? row.previous!.record : row.record,
			plan: prev ? row.previous!.plan : row.plan,
			status: row.status,
			previous: prev
		};
	}

	function shiftName(plan: DailyRow['plan']): string {
		if (plan.kind === 'off' || plan.kind === 'holiday') return plan.holiday ?? t('attendance.shift.off');
		return plan.kind === 'shift' ? (plan.shift_name ?? '') : t('attendance.shift.default');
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

	/** One-line summary for the phone list (10.5); without the time for the split list (04.2). */
	function subText(e: PanelEntry, withTime = true): string {
		if (e.previous) return t('attendance.place.missing_out_prev');
		const rec = e.record;
		if (rec?.in_at) {
			const ps = placeState(rec.in_at, rec.in_flags, rec.in_lat);
			const dist = formatMeters(rec.in_distance_m, i18n.locale);
			const where =
				ps === 'none'
					? t('attendance.place.none')
					: ps === 'outside'
						? t('attendance.place.outside', { distance: dist })
						: t('attendance.place.ok', { place: e.row.location_name, distance: dist });
			return withTime ? `${formatClock(rec.in_at, tz)} · ${where}` : where;
		}
		const start = e.plan.schedule ? ` ${formatHM(e.plan.schedule.start_min)}` : '';
		if (e.status === 'not_yet' || e.status === 'absent') return withTime ? `${t('attendance.place.not_clocked')} · ${shiftName(e.plan)}${start}` : t('attendance.place.not_clocked');
		return shiftName(e.plan);
	}

	function openPanel(row: DailyRow) {
		menuFor = null;
		panel = entryOf(row);
		panelOpen = true;
	}
	function openCorrect(e: PanelEntry) {
		menuFor = null;
		correctTarget = { employee_id: e.row.employee_id, name: e.row.name, date: e.date, plan: e.plan, record: e.record };
		correctOpen = true;
	}
	function openAlfa(e: PanelEntry, unmark: boolean) {
		menuFor = null;
		alfaTarget = { employee_id: e.row.employee_id, name: e.row.name, date: e.date, unmark };
		alfaOpen = true;
	}
	const canMark = (e: PanelEntry) => !e.previous && !e.record?.in_at && !e.record?.unexcused && (e.status === 'absent' || e.status === 'not_yet');

	function toggleTile(tile: TileFilter) {
		filters.tile = filters.tile === tile ? null : tile;
	}
</script>

<svelte:window
	onclick={(e) => menuFor !== null && !(e.target as HTMLElement).closest('.menu-wrap') && (menuFor = null)}
	onkeydown={(e) => split && e.key === 'Escape' && !correctOpen && !alfaOpen && (panelOpen = false)}
/>

<ViewSwitch current="daily">
	<StepNav
		label={current ? formatDate(current, { weekday: true }) : '…'}
		prevLabel={t('attendance.nav.prev_day')}
		nextLabel={t('attendance.nav.next_day')}
		onprev={() => current && onnav(addDays(current, -1))}
		onnext={() => current && onnav(addDays(current, 1))}
		nextDisabled={!!data && current >= data.today}
		pick="date"
		value={current}
		onpick={onnav}
	/>
	{#if !split}<LocationChip {locations} value={location} onchange={onlocation} />{/if}
</ViewSwitch>

{#if error}
	<div class="content">
		<div class="note" data-tone="red" role="alert">
			<Icon name="alert" size={16} /><span class="spacer">{tError(error)}</span><Button variant="secondary" onclick={load}>{t('common.retry')}</Button>
		</div>
	</div>
{:else if !data || !groups}
	<p class="content hint">{t('common.loading')}</p>
{:else}
	{@const s = data.summary}
	{#if split && panel}
		<div class="split">
			<div class="split-list">
				{#each [['attention', 'flag', groups.attention], ['clocked_in', 'circleCheck', groups.clockedIn], ['other', 'calendar', groups.other]] as const as [key, icon, rows], gi (key)}
					{#if rows.length}
						<div class="group-row split-group">
							<button type="button" class="group-btn" aria-expanded={!collapsed[key]} onclick={() => (collapsed[key] = !collapsed[key])}>
								<Icon name={collapsed[key] ? 'chevronRight' : 'chevronDown'} size={14} /><Icon name={icon} size={15} />{t(`attendance.group.${key}`)}<span class="group-count">{rows.length}</span>
							</button>
						</div>
						{#if !collapsed[key]}
							<table class="table mini">
								{#if gi === firstGroup}
									<thead>
										<tr>
											<th scope="col">{t('attendance.col.name')}</th>
											<th scope="col" class="m-time">{t('attendance.col.in')}</th>
											<th scope="col" class="m-status">{t('attendance.col.status')}</th>
										</tr>
									</thead>
								{/if}
								<tbody>
									{#each rows as row (row.employee_id)}
										{@const e = entryOf(row)}
										{@const st = statusOf(e)}
										<tr class="clickable" class:selected={panel.row.employee_id === row.employee_id} onclick={() => openPanel(row)}>
											<td class="who">
												<span class="row">
													<Avatar name={row.name} src={row.has_photo ? `/api/v1/employees/${row.employee_id}/photo` : null} size={24} />
													<span class="list-main">
														<button type="button" class="name-btn ellipsis" aria-current={panel.row.employee_id === row.employee_id} onclick={(ev) => (ev.stopPropagation(), openPanel(row))}>{row.name}</button>
														<span class="small muted ellipsis">{subText(e, false)}</span>
													</span>
												</span>
											</td>
											<td class="m-time"><span class:mono={!!e.record?.in_at} class:tertiary={!e.record?.in_at}>{e.record?.in_at ? formatClock(e.record.in_at, tz) : '–'}</span></td>
											<td class="m-status"><Badge tone={st.tone} label={st.label} /></td>
										</tr>
									{/each}
								</tbody>
							</table>
						{/if}
					{/if}
				{/each}
			</div>
			<RecordPanel inline entry={panel} {tz} today={data.today} {locations} oncorrect={() => panel && openCorrect(panel)} onalfa={(unmark) => panel && openAlfa(panel, unmark)} onclose={() => (panelOpen = false)} />
		</div>
	{:else}
	<div class="counters">
		<button type="button" class="tile" aria-pressed={filters.tile === 'clocked_in'} onclick={() => toggleTile('clocked_in')}>
			<span class="t-label"><i data-tone="green"></i><span class="hide-phone">{t('attendance.tile.clocked_in')}</span><span class="hide-laptop">{t('attendance.tile.short_in')}</span></span>
			<span class="t-value">{s.clocked_in}<small class="hide-phone">{t('attendance.tile.total', { n: s.total })}</small></span>
		</button>
		<button type="button" class="tile" aria-pressed={filters.tile === 'late'} onclick={() => toggleTile('late')}>
			<span class="t-label"><i data-tone="yellow"></i><span class="hide-phone">{t('attendance.tile.late')}</span><span class="hide-laptop">{t('attendance.tile.short_late')}</span></span>
			<span class="t-value">{s.late}</span>
		</button>
		<button type="button" class="tile" aria-pressed={filters.tile === 'not_in'} onclick={() => toggleTile('not_in')}>
			<span class="t-label"><i data-tone="red"></i><span class="hide-phone">{t('attendance.tile.not_in')}</span><span class="hide-laptop">{t('attendance.tile.short_not_in')}</span></span>
			<span class="t-value">{s.not_in}</span>
		</button>
		<button type="button" class="tile hide-phone" aria-pressed={filters.tile === 'missing_out'} onclick={() => toggleTile('missing_out')}>
			<span class="t-label"><i data-tone="blue"></i>{t('attendance.tile.missing_out')}</span>
			<span class="t-value">{s.missing_out_yesterday}<small>{t('attendance.tile.yesterday')}</small></span>
		</button>
		<button type="button" class="tile" aria-pressed={filters.tile === 'flagged'} onclick={() => toggleTile('flagged')}>
			<span class="t-label"><i data-tone="gray"></i><span class="hide-phone">{t('attendance.tile.attention')}</span><span class="hide-laptop">{t('attendance.tile.short_flagged')}</span></span>
			<span class="t-value">{s.flagged}<small class="hide-phone">{t('attendance.tile.flagged')}</small></span>
		</button>
	</div>

	<!-- Phone (Figma 10.5): no filter row; the stat tiles still filter. -->
	<div class="filters hide-phone">
		<label class="chip">
			<Icon name="circleDash" size={14} /><span class="sr">{t('attendance.filter.status')}</span>
			<select class:ph={!filters.status} bind:value={filters.status} aria-label={t('attendance.filter.status')}>
				<option value="">{t('attendance.filter.status')}</option>
				{#each statuses as st (st)}<option value={st}>{t(dayStatus(st).key)}</option>{/each}
			</select>
		</label>
		<label class="chip">
			<Icon name="layers" size={14} />
			<select class:ph={!filters.shift} bind:value={filters.shift} aria-label={t('attendance.filter.shift')}>
				<option value="">{t('attendance.filter.shift')}</option>
				{#each shifts as [key, name] (key)}<option value={key}>{name}</option>{/each}
			</select>
		</label>
		<button type="button" class="chip" aria-pressed={filters.corrected} onclick={() => (filters.corrected = !filters.corrected)}>
			<Icon name="edit" size={14} />{t('attendance.filter.corrected')}
		</button>
		<span class="spacer"></span>
		<span class="hint hide-phone">{t('attendance.filter.sort_hint')}</span>
	</div>

	{#if !data.rows.length}
		<Empty icon="users" title={t('attendance.empty.daily')} />
	{:else if !groups.attention.length && !groups.clockedIn.length && !groups.other.length}
		<Empty icon="filter" title={t('attendance.empty.filter')} />
	{:else}
		<div class="hide-laptop phone-list">
			{#each [['attention', groups.attention], ['clocked_in', groups.clockedIn], ['other', groups.other]] as const as [key, rows] (key)}
				{#if rows.length}
					<p class="group-label">{t(`attendance.group.${key}`)} <span class="count">{rows.length}</span></p>
					<ul class="card list">
						{#each rows as row (row.employee_id)}
							{@const e = entryOf(row)}
							{@const st = statusOf(e)}
							<li>
								<button type="button" class="person" onclick={() => openPanel(row)}>
									<Avatar name={row.name} src={row.has_photo ? `/api/v1/employees/${row.employee_id}/photo` : null} size={30} />
									<span class="list-main">
										<span class="ellipsis">{row.name}</span>
										<span class="small muted ellipsis">{subText(e)}</span>
									</span>
									<Badge tone={st.tone} label={st.label} />
									<Icon name="chevronRight" size={14} />
								</button>
							</li>
						{/each}
					</ul>
				{/if}
			{/each}
		</div>
		<table class="table daily hide-phone">
			<colgroup><col /><col class="w-shift" /><col class="w-time" /><col class="w-time" /><col class="w-place" /><col class="w-status" /><col class="w-act" /></colgroup>
			{#each [['attention', 'flag', groups.attention], ['clocked_in', 'circleCheck', groups.clockedIn], ['other', 'calendar', groups.other]] as const as [key, icon, rows], gi (key)}
				{#if rows.length}
					<tbody>
						<tr class="group-row">
							<td colspan="7">
								<button type="button" class="group-btn" aria-expanded={!collapsed[key]} onclick={() => (collapsed[key] = !collapsed[key])}>
									<Icon name={collapsed[key] ? 'chevronRight' : 'chevronDown'} size={14} /><Icon name={icon} size={15} />{t(`attendance.group.${key}`)}<span class="group-count">{rows.length}</span>
								</button>
							</td>
						</tr>
						<!-- Figma puts the column header under the first group's header. -->
						{#if gi === firstGroup && !collapsed[key]}
							<tr>
								<th scope="col">{t('attendance.col.name')}</th>
								<th scope="col">{t('attendance.col.shift')}</th>
								<th scope="col">{t('attendance.col.in')}</th>
								<th scope="col">{t('attendance.col.out')}</th>
								<th scope="col">{t('attendance.col.place')}</th>
								<th scope="col">{t('attendance.col.status')}</th>
								<th scope="col" class="act"><span class="sr">{t('attendance.col.actions')}</span></th>
							</tr>
						{/if}
						{#if !collapsed[key]}
						{#each rows as row (row.employee_id)}
							{@const e = entryOf(row)}
							{@const rec = e.record}
							{@const st = statusOf(e)}
							{@const ps = placeState(rec?.in_at ?? null, rec?.in_flags ?? '', rec?.in_lat ?? null)}
							<tr class="clickable" onclick={() => openPanel(row)}>
								<td class="who">
									<span class="row">
										<Avatar name={row.name} src={row.has_photo ? `/api/v1/employees/${row.employee_id}/photo` : null} size={24} />
										<button type="button" class="name-btn ellipsis" onclick={(ev) => (ev.stopPropagation(), openPanel(row))}>{row.name}</button>
									</span>
								</td>
								<td data-label={t('attendance.col.shift')} class="body-text">
									{e.previous ? t('attendance.shift.prev', { name: shiftName(e.plan), date: formatDate(e.date, { year: false }) }) : shiftName(e.plan)}
								</td>
								<td data-label={t('attendance.col.in')}><span class:mono={!!rec?.in_at} class:tertiary={!rec?.in_at}>{rec?.in_at ? formatClock(rec.in_at, tz) : '–'}</span></td>
								<td data-label={t('attendance.col.out')}><span class:mono={!!rec?.out_at} class:tertiary={!rec?.out_at}>{rec?.out_at ? formatClock(rec.out_at, tz) : '–'}</span></td>
								<td data-label={t('attendance.col.place')}>
									<span class="place" data-state={ps}>
										{#if e.previous}
											<Icon name="clock" size={14} />{t('attendance.place.missing_out_prev')}
										{:else if ps === 'ok'}
											<Icon name="mapPin" size={14} />{t('attendance.place.ok', { place: row.location_name, distance: formatMeters(rec?.in_distance_m, i18n.locale) })}
										{:else if ps === 'outside'}
											<Icon name="mapPin" size={14} />{t('attendance.place.outside', { distance: formatMeters(rec?.in_distance_m, i18n.locale) })}
										{:else if ps === 'none'}
											<Icon name="mapPinOff" size={14} />{t('attendance.place.none')}
										{:else if row.status === 'not_yet' || row.status === 'absent'}
											<Icon name="mapPin" size={14} />{t('attendance.place.not_clocked')}
										{:else}
											<span class="tertiary">–</span>
										{/if}
									</span>
								</td>
								<td data-label={t('attendance.col.status')}><Badge tone={st.tone} label={st.label} /></td>
								<td class="act">
									<span class="menu-wrap">
										<button
											type="button"
											class="more"
											aria-label={t('attendance.menu.label', { name: row.name })}
											aria-expanded={menuFor === row.employee_id}
											onclick={(ev) => (ev.stopPropagation(), (menuFor = menuFor === row.employee_id ? null : row.employee_id))}
										>
											<Icon name="more" size={16} />
										</button>
										{#if menuFor === row.employee_id}
											<span class="menu" role="menu">
												<button type="button" role="menuitem" onclick={(ev) => (ev.stopPropagation(), openPanel(row))}><Icon name="eye" size={14} />{t('attendance.menu.detail')}</button>
												<button type="button" role="menuitem" onclick={(ev) => (ev.stopPropagation(), openCorrect(e))}><Icon name="edit" size={14} />{t('attendance.menu.correct')}</button>
												{#if canMark(e)}
													<button type="button" role="menuitem" class="danger" onclick={(ev) => (ev.stopPropagation(), openAlfa(e, false))}><Icon name="flag" size={14} />{t('attendance.menu.mark_alfa')}</button>
												{:else if rec?.unexcused}
													<button type="button" role="menuitem" onclick={(ev) => (ev.stopPropagation(), openAlfa(e, true))}><Icon name="flag" size={14} />{t('attendance.menu.unmark_alfa')}</button>
												{/if}
											</span>
										{/if}
									</span>
								</td>
							</tr>
						{/each}
						{/if}
					</tbody>
				{/if}
			{/each}
		</table>
	{/if}
	{/if}
{/if}

{#if !wide.current}
<RecordPanel
	bind:open={panelOpen}
	entry={panel}
	{tz}
	today={data?.today ?? ''}
	{locations}
	oncorrect={() => panel && openCorrect(panel)}
	onalfa={(unmark) => panel && openAlfa(panel, unmark)}
/>
{/if}
<CorrectDialog bind:open={correctOpen} target={correctTarget} {tz} onsaved={load} />
<AlfaDialog bind:open={alfaOpen} target={alfaTarget} onsaved={load} />

<style>
	.counters {
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		gap: 12px;
		padding: 16px 20px;
		border-bottom: 1px solid var(--border-default);
	}
	.tile {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		text-align: left;
		color: inherit;
		cursor: pointer;
		font: inherit;
	}
	.tile[aria-pressed='true'] {
		border-color: var(--icon-primary);
	}
	.t-label {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-13);
		line-height: 18px;
		color: var(--text-secondary);
	}
	.t-label i {
		width: 7px;
		height: 7px;
		border-radius: 2px;
		flex: none;
		background: var(--icon-secondary);
	}
	.t-label i[data-tone='green'] {
		background: var(--status-green-text);
	}
	.t-label i[data-tone='yellow'] {
		background: var(--status-yellow-text);
	}
	.t-label i[data-tone='red'] {
		background: var(--status-red-text);
	}
	.t-label i[data-tone='blue'] {
		background: var(--status-blue-text);
	}
	.t-value {
		display: flex;
		align-items: baseline;
		gap: 5px;
		font-size: 20px;
		line-height: 20px;
	}
	.t-value small {
		font-size: var(--text-12);
		line-height: 16px;
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.filters {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px;
		min-height: 52px;
		padding: 8px 20px;
		border-bottom: 1px solid var(--border-default);
	}
	/* Column widths from Figma 04.1 (content + 16px gap). */
	.w-shift {
		width: 106px;
	}
	.w-time {
		width: 76px;
	}
	.w-place {
		width: 216px;
	}
	.w-status {
		width: 166px;
	}
	.w-act {
		width: 36px;
	}
	/* Figma columns: text at the column start, 16px gap after it. */
	.daily {
		table-layout: fixed;
	}
	.daily :is(th, td) {
		padding-right: 16px;
	}
	.daily :is(th, td):not(:first-child) {
		padding-left: 0;
	}
	.daily .act {
		padding-right: 20px;
	}
	.group-btn {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-primary);
		font: inherit;
		font-weight: var(--weight-regular);
		cursor: pointer;
	}
	.group-btn :global(svg) {
		color: var(--icon-secondary);
	}
	.group-count {
		font-weight: var(--weight-regular);
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	.who {
		max-width: 0;
		width: 100%;
	}
	.name-btn {
		border: 0;
		background: none;
		padding: 0;
		color: inherit;
		font: inherit;
		cursor: pointer;
		text-align: left;
		min-width: 0;
	}
	.body-text {
		color: var(--text-body);
	}
	.daily td:not(.who) {
		white-space: nowrap;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
	}
	.place {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--text-body);
	}
	.place :global(svg) {
		flex: none;
		color: var(--icon-secondary);
	}
	.place[data-state='outside'] :global(svg) {
		color: var(--status-yellow-text);
	}
	.place[data-state='none'] :global(svg) {
		color: var(--status-red-text);
	}
	.act {
		position: relative;
	}
	.menu-wrap {
		position: relative;
		display: inline-flex;
	}
	.more {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		margin: 0 -6px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.more:hover {
		background: var(--bg-muted);
	}
	.menu {
		position: absolute;
		right: 0;
		top: 30px;
		z-index: 10;
		display: flex;
		flex-direction: column;
		min-width: 180px;
		padding: 4px;
		background: var(--bg-surface);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		box-shadow: var(--shadow-xs);
	}
	.menu button {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 32px;
		padding: 0 10px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--text-primary);
		text-align: left;
		cursor: pointer;
		white-space: nowrap;
	}
	.menu button:hover {
		background: var(--bg-muted);
	}
	.menu .danger {
		color: var(--text-negative);
	}
	.sr {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
	.split {
		display: grid;
		grid-template-columns: 400px minmax(0, 1fr);
		min-height: calc(100vh - 106px);
	}
	.split-list {
		border-right: 1px solid var(--border-default);
	}
	.split-group {
		display: flex;
		align-items: center;
		height: 40px;
		padding: 0 20px;
		background: var(--bg-muted);
	}
	.mini {
		table-layout: fixed;
	}
	.mini td {
		height: 56px;
	}
	.mini :is(th, td) {
		padding-right: 16px;
	}
	.mini :is(th, td):not(:first-child) {
		padding-left: 0;
	}
	.mini .m-time {
		width: 66px;
	}
	.mini .m-status {
		width: 140px;
	}
	.mini tr.selected td {
		background: var(--bg-muted);
	}
	.mini .list-main {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.phone-list {
		padding: 4px 16px 16px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.group-label {
		margin: 8px 0 0;
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
	}
	.person {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		min-height: 56px;
		padding: 8px 12px;
		border: 0;
		background: none;
		color: inherit;
		text-align: left;
		cursor: pointer;
	}
	.person :global(svg) {
		flex: none;
		color: var(--icon-secondary);
	}
	@media (max-width: 760px) {
		.counters {
			grid-template-columns: repeat(4, 1fr);
			gap: 6px;
			padding: 12px 16px;
		}
		.tile {
			padding: 8px;
			gap: 4px;
		}
		.t-label {
			font-size: var(--text-12);
		}
		.t-value {
			font-size: 18px;
		}
		.filters {
			padding: 8px 16px;
		}
	}
</style>
