<!--
  "Kehadiran 7 hari" (Figma 02.1 right card): on-time % per day, each bar
  labelled with its number (not color alone), and clocked-in per location.
-->
<script lang="ts">
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Bar, LocationBar } from './types.js';

	let { bars, summary, range, locations }: { bars: Bar[]; summary: number | null; range: string; locations: LocationBar[] } = $props();
</script>

<section class="card box">
	<header class="head">
		<Icon name="bars" size={16} />
		<h2>{t('home.week_title')}</h2>
		<span class="spacer"></span>
		<span class="hint">{range}</span>
	</header>
	<div class="summary">
		<span class="big">{summary === null ? '–' : `${summary}%`}</span>
		<span class="hint">{t('home.on_time')}</span>
	</div>
	<ol class="chart" aria-label={t('home.week_title')}>
		{#each bars as b (b.date)}
			<li class:today={b.today}>
				<span class="track">
					<span class="pct">{b.pct === null ? '–' : `${b.pct}%`}</span>
					<span class="bar" style:--h="{b.pct ?? 0}%"></span>
				</span>
				<span class="day">{b.weekday}</span>
			</li>
		{/each}
	</ol>
	{#if locations.length > 1}
		<div class="locs">
			<span class="hint">{t('home.by_location')}</span>
			{#each locations as l, i (l.id)}
				<div class="loc">
					<div class="loc-row">
						<span class="loc-tile" class:alt={i % 2 === 1}><Icon name="building" size={10} /></span>
						<span class="ellipsis grow">{l.name}</span>
						<span class="mono">{l.clockedIn}/{l.total}</span>
					</div>
					<span class="progress" role="presentation"><span style:width="{l.total ? (l.clockedIn * 100) / l.total : 0}%"></span></span>
				</div>
			{/each}
		</div>
	{/if}
</section>

<style>
	.box {
		overflow: hidden;
		/* Fills the column so its bottom lines up with the left column (Figma 02.1). */
		flex: 1;
		display: flex;
		flex-direction: column;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 48px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border-subtle);
	}
	h2 {
		margin: 0;
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	.summary {
		display: flex;
		align-items: baseline;
		gap: 10px;
		padding: 16px 20px 0;
	}
	.big {
		font-size: var(--text-28);
		line-height: var(--lh-28);
		font-weight: var(--weight-medium);
	}
	.chart {
		list-style: none;
		margin: 0;
		padding: 16px 20px 12px;
		flex: 1;
		display: grid;
		grid-template-columns: repeat(7, 1fr);
		gap: 14px;
	}
	.chart li {
		min-height: 0;
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 6px;
	}
	.pct {
		text-align: center;
		font-family: var(--font-mono);
		font-size: 10px;
		color: var(--text-secondary);
	}
	.today .pct {
		color: var(--text-primary);
	}
	.track {
		flex: 1;
		min-height: 132px;
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		gap: 4px;
	}
	.bar {
		display: block;
		width: 100%;
		/* 100% leaves room for the percentage label above the tallest bar. */
		height: calc(var(--h) * 0.85);
		min-height: 2px;
		border-radius: 4px 4px 0 0;
		background: var(--accent-purple-soft);
	}
	.today .bar {
		background: var(--chart-line);
	}
	.day {
		text-align: center;
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.today .day {
		color: var(--text-primary);
		font-weight: var(--weight-medium);
	}
	.locs {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 14px 20px 16px;
		border-top: 1px solid var(--border-subtle);
	}
	.loc {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.loc-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.loc-tile {
		display: grid;
		place-items: center;
		width: 16px;
		height: 16px;
		border-radius: 4px;
		background: var(--accent-brand);
		color: var(--on-brand);
	}
	.loc-tile.alt {
		background: var(--accent-green);
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-body);
	}
	.progress {
		display: block;
		height: 6px;
		border-radius: 3px;
		background: var(--bg-muted);
		overflow: hidden;
	}
	.progress span {
		display: block;
		height: 100%;
		background: var(--chart-line);
		border-radius: 3px;
	}
</style>
