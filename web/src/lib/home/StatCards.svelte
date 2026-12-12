<!-- Four counters (Figma 02.1 stats row; phone 10.1 2x2 tiles). The dot color always comes with a label. -->
<script lang="ts">
	import { Icon } from '#lib/components/index.js';
	import type { Stat } from './types.js';

	let { stats }: { stats: Stat[] } = $props();
</script>

<div class="stats">
	{#each stats as s (s.label)}
		<div class="stat" data-tone={s.tone}>
			<div class="head">
				<span class="dot phone-only" aria-hidden="true"></span>
				<span class="stat-label">{s.label}</span>
				<span class="icon"><Icon name={s.icon} size={16} /></span>
			</div>
			<div class="value">{s.value}{#if s.total}<span class="total">{` / ${s.total}`}</span>{/if}</div>
			<div class="caption"><span class="dot" aria-hidden="true"></span><span>{s.caption}</span></div>
		</div>
	{/each}
</div>

<style>
	.stats {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 16px;
	}
	.stat {
		display: flex;
		flex-direction: column;
		gap: 14px;
		min-height: 134px;
		padding: 16px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-lg);
		min-width: 0;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.stat-label {
		flex: 1;
		font-size: 15px;
	}
	.icon {
		color: var(--icon-secondary);
		display: grid;
	}
	.value {
		font-size: var(--text-28);
		line-height: var(--lh-28, 1.2);
		font-weight: var(--weight-medium);
	}
	.total {
		font-size: var(--text-28);
	}
	.caption {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: var(--text-13);
		color: var(--text-secondary);
		min-width: 0;
	}
	.caption span:last-child {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.dot {
		width: 7px;
		height: 7px;
		flex: none;
		border-radius: 2px;
		background: var(--icon-secondary);
	}
	[data-tone='green'] .dot {
		background: var(--status-green-text);
	}
	[data-tone='yellow'] .dot {
		background: var(--status-yellow-text);
	}
	[data-tone='red'] .dot {
		background: var(--status-red-text);
	}
	.phone-only {
		display: none;
	}
	@media (max-width: 1000px) and (min-width: 761px) {
		.stats {
			grid-template-columns: repeat(2, 1fr);
		}
	}
	@media (max-width: 760px) {
		.stats {
			grid-template-columns: 1fr 1fr;
			gap: 8px;
		}
		/* Figma 10.1: 66px cards, 18px label, 20px value. */
		.stat {
			min-height: 0;
			gap: 6px;
			padding: 10px 12px;
		}
		.phone-only {
			display: block;
		}
		.stat-label {
			font-size: var(--text-13);
			line-height: 18px;
			color: var(--text-secondary);
		}
		.icon,
		.caption {
			display: none;
		}
		.value {
			font-size: 20px;
			line-height: 20px;
		}
		.total {
			/* Small "/ 46" must not make the 20px line taller. */
			line-height: 1;
			font-size: var(--text-12);
			color: var(--text-secondary);
			font-weight: var(--weight-regular);
		}
	}
</style>
