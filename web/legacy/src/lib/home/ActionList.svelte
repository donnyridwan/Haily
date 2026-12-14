<!-- "Perlu tindakan" (Figma 02.1 card; phone 10.1 list). Rows with nothing to do are left out by the caller. -->
<script lang="ts">
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Action } from './types.js';

	let { actions }: { actions: Action[] } = $props();
	const laptopCount = $derived(actions.filter((a) => !a.phoneOnly).length);
</script>

<section class="card box">
	<header class="head hide-phone">
		<Icon name="inbox" size={16} />
		<h2>{t('home.action_needed')}</h2>
		{#if laptopCount}<span class="count">{laptopCount}</span>{/if}
	</header>
	<h2 class="phone-title hide-laptop">{t('home.action_needed')}</h2>
	{#if actions.length === 0}
		<p class="all-clear"><Icon name="circleCheck" size={16} />{t('home.all_clear')}</p>
	{:else}
		<ul class="rows">
			{#each actions as a (a.key)}
				<li class:hide-laptop={a.phoneOnly}>
					<a class="row-link" href={a.href}>
						<span class="tile"><Icon name={a.icon} size={15} /></span>
						<span class="text">
							<span class="ellipsis">{a.title}</span>
							<span class="sub ellipsis">{a.sub}</span>
						</span>
						<span class="count">{a.count}</span>
						<Icon name="chevronRight" size={15} />
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.box {
		overflow: hidden;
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
	.rows {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.rows li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.row-link {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 54px;
		padding: 0 16px;
		color: inherit;
		text-decoration: none;
	}
	.row-link:hover {
		background: var(--bg-subtle);
	}
	.row-link > :global(svg) {
		color: var(--icon-secondary);
		flex: none;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		flex: none;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.sub {
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.all-clear {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		padding: 16px;
		color: var(--text-secondary);
	}
	@media (max-width: 760px) {
		.box {
			border: 0;
			overflow: visible;
		}
		.phone-title {
			margin: 0 0 12px;
			padding-top: 4px;
			font-size: 16px;
			line-height: 20px;
		}
		.rows,
		.all-clear {
			border: 1px solid var(--border-default);
			border-radius: var(--radius-lg);
			overflow: hidden;
		}
		.row-link {
			min-height: 58px;
			padding: 0 12px;
			gap: 10px;
		}
	}
</style>
