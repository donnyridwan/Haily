<!-- 04.5 Monthly recap per employee, with totals and the spreadsheet download. -->
<script lang="ts">
	import { ApiError, get, qs } from '#lib/api/client.js';
	import { Avatar, Button, Empty, Icon } from '#lib/components/index.js';
	import { formatDuration, formatMonth, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import LocationChip from './LocationChip.svelte';
	import StepNav from './StepNav.svelte';
	import ViewSwitch from './ViewSwitch.svelte';
	import { daysInMonth, shiftMonth } from './week.js';
	import type { Counts, Location, Monthly } from './types.js';

	let {
		month,
		location,
		locations,
		tz,
		onnav,
		onlocation
	}: { month: string | null; location: string; locations: Location[]; tz: string; onnav: (m: string) => void; onlocation: (v: string) => void } = $props();

	let data = $state<Monthly | null>(null);
	let error = $state<string | null>(null);
	let search = $state('');

	async function load() {
		error = null;
		try {
			data = await get<Monthly>(`/attendance/monthly${qs({ month, location_id: location })}`);
		} catch (e) {
			error = e instanceof ApiError ? e.code : 'unknown';
		}
	}
	$effect(() => {
		void month;
		void location;
		data = null;
		load();
	});

	const current = $derived(data ? `${data.year}-${String(data.month).padStart(2, '0')}` : (month ?? ''));
	const thisMonth = $derived(isoDate(new Date(), tz).slice(0, 7));
	const rows = $derived((data?.rows ?? []).filter((r) => r.name.toLowerCase().includes(search.trim().toLowerCase())));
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
	const totals = $derived(cols.map((c) => rows.reduce((sum, r) => sum + c.value(r.counts), 0)));
	const period = $derived.by(() => {
		if (!current) return '';
		const last = current === thisMonth ? Number(isoDate(new Date(), tz).slice(8, 10)) : daysInMonth(current);
		const mon = new Intl.DateTimeFormat(i18n.locale === 'id' ? 'id-ID' : 'en-GB', { month: 'short', timeZone: 'UTC' })
			.format(new Date(`${current}-15T12:00:00Z`))
			.replace('.', '');
		const workDays = Math.max(0, ...(data?.rows ?? []).map((r) => r.counts.scheduled));
		return t(current === thisMonth ? 'attendance.monthly.period_running' : 'attendance.monthly.period', { range: `1–${last} ${mon}`, n: workDays });
	});
	const exportUrl = $derived(`/api/v1/attendance/export${qs({ month: current, location_id: location, lang: i18n.locale })}`);
</script>

<ViewSwitch current="monthly">
	<StepNav
		label={current ? formatMonth(current) : '…'}
		prevLabel={t('attendance.nav.prev_month')}
		nextLabel={t('attendance.nav.next_month')}
		onprev={() => current && onnav(shiftMonth(current, -1))}
		onnext={() => current && onnav(shiftMonth(current, 1))}
		nextDisabled={current >= thisMonth}
		pick="month"
		value={current}
		onpick={onnav}
	/>
	<a class="dl" href={exportUrl} download><Icon name="download" size={15} />{t('attendance.download')}</a>
</ViewSwitch>

<div class="filters">
	<label class="search-box">
		<Icon name="search" size={14} />
		<input type="search" bind:value={search} placeholder={t('attendance.monthly.search')} aria-label={t('attendance.monthly.search')} />
	</label>
	<LocationChip {locations} value={location} onchange={onlocation} />
	<span class="spacer"></span>
	<span class="hint">{period}</span>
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
	<Empty icon="users" title={t('attendance.monthly.empty')} />
{:else}
	<table class="table monthly">
		<colgroup><col />{#each cols as c (c.key)}<col class="c-col" />{/each}</colgroup>
		<thead>
			<tr>
				<th>{t('attendance.col.name')}</th>
				{#each cols as c (c.key)}<th class="c">{t(`attendance.monthly.${c.key}`)}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each rows as r (r.employee_id)}
				<tr>
					<td class="who">
						<span class="row">
							<Avatar name={r.name} src={r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null} size={24} />
							<a class="ellipsis name" href="/employees/{r.employee_id}">{r.name}</a>
						</span>
					</td>
					{#each cols as c (c.key)}
						{@const v = c.value(r.counts)}
						<td class="c" data-label={t(`attendance.monthly.${c.key}`)}><span class="mono" class:zero={v === 0}>{c.fmt && v ? c.fmt(v) : v}</span></td>
					{/each}
				</tr>
			{/each}
		</tbody>
		<tfoot>
			<tr>
				<td class="muted">{t('attendance.monthly.total', { n: rows.length })}</td>
				{#each cols as c, i (c.key)}<td class="c" data-label={t(`attendance.monthly.${c.key}`)}><span class="mono">{c.fmt && totals[i] ? c.fmt(totals[i]) : totals[i]}</span></td>{/each}
			</tr>
		</tfoot>
	</table>
{/if}

<style>
	.dl {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 32px;
		padding: 0 11px 0 9px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-button);
		background: var(--action-secondary-bg);
		color: var(--action-secondary-text);
		font-size: var(--text-14);
		font-weight: var(--weight-medium);
		text-decoration: none;
		box-shadow: var(--shadow-xs);
		white-space: nowrap;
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
	.search-box {
		width: 220px;
	}
	/* Figma 04.5: 86px centred number columns; the last one ends 20px from the edge. */
	.monthly {
		table-layout: fixed;
	}
	.c-col {
		width: 86px;
	}
	.c-col:last-child {
		width: 92px;
	}
	.c {
		padding-left: 0;
		padding-right: 0;
		text-align: center;
		white-space: nowrap;
	}
	.c:last-child {
		padding-right: 20px;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
	}
	.zero {
		color: var(--text-tertiary);
	}
	.name {
		color: inherit;
		text-decoration: none;
	}
	.name:hover {
		text-decoration: underline;
	}
	.who {
		max-width: 0;
		width: 100%;
	}
	@media (max-width: 760px) {
		.filters {
			padding: 8px 16px;
		}
		.search-box {
			width: 100%;
		}
		.who {
			max-width: none;
		}
		.monthly :global(tbody tr),
		.monthly :global(tfoot tr) {
			display: grid;
			grid-template-columns: repeat(4, 1fr);
		}
		.monthly :global(tr > td:first-child) {
			grid-column: 1 / -1;
		}
		.dl {
			flex: 1;
			justify-content: center;
		}
	}
</style>
