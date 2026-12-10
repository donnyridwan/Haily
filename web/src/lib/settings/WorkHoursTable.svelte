<!-- Work week (Figma 08.4): per day a switch, start and end time, or "Off". -->
<script lang="ts">
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { parseHM, toTimeInput } from '#lib/format.js';
	import Toggle from './Toggle.svelte';
	import type { WorkDay } from './types.js';

	let { days = $bindable() }: { days: WorkDay[] } = $props();

	function setTime(d: WorkDay, which: 'start_min' | 'end_min', v: string) {
		const m = parseHM(v);
		if (m !== null) d[which] = m;
	}
</script>

<div class="week">
	{#each days as d (d.weekday)}
		<div class="day">
			<Toggle bind:checked={d.is_workday} label={t('settings.hours.workday_of', { day: t(`weekday.${d.weekday}`) })} />
			<span class="name" class:off={!d.is_workday}>{t(`weekday.${d.weekday}`)}</span>
			{#if d.is_workday}
				<span class="input time">
					<Icon name="clock" size={15} />
					<input
						type="time"
						value={toTimeInput(d.start_min)}
						onchange={(e) => setTime(d, 'start_min', e.currentTarget.value)}
						aria-label={t('settings.hours.start_of', { day: t(`weekday.${d.weekday}`) })}
					/>
				</span>
				<span class="muted">–</span>
				<span class="input time">
					<Icon name="clock" size={15} />
					<input
						type="time"
						value={toTimeInput(d.end_min)}
						onchange={(e) => setTime(d, 'end_min', e.currentTarget.value)}
						aria-label={t('settings.hours.end_of', { day: t(`weekday.${d.weekday}`) })}
					/>
				</span>
				{#if d.end_min < d.start_min}<span class="hint">{t('settings.hours.overnight')}</span>{/if}
			{:else}
				<span class="muted">{t('settings.hours.off')}</span>
			{/if}
		</div>
	{/each}
</div>

<style>
	.week {
		max-width: 620px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
	}
	.day {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 12px;
		min-height: 54px;
		padding: 8px 16px;
		border-bottom: 1px solid var(--border-subtle);
	}
	.day:last-child {
		border-bottom: 0;
	}
	.name {
		width: 100px;
		font-weight: var(--weight-medium);
	}
	.name.off {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.time {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 116px;
		padding: 0 10px;
		color: var(--icon-secondary);
	}
	.time:focus-within {
		border-color: var(--icon-primary);
	}
	.time input {
		flex: 1;
		min-width: 0;
		height: 36px;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--text-primary);
		font: inherit;
	}
	.time input::-webkit-calendar-picker-indicator {
		display: none;
	}
	@media (max-width: 760px) {
		.day {
			padding: 8px 12px;
			gap: 8px;
		}
		.name {
			width: auto;
			flex: 1;
		}
		.time {
			width: 104px;
		}
	}
</style>
