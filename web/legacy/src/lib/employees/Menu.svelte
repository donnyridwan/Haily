<!-- Small action menu behind an icon button (ikon/more). Closes on choice, outside click or Escape. -->
<script lang="ts">
	import { Icon, type IconName } from '#lib/components/index.js';

	export type MenuItem = { label: string; icon: IconName; onclick: () => void; danger?: boolean };

	let { label, items, boxed = false }: { label: string; items: MenuItem[]; boxed?: boolean } = $props();
	let open = $state(false);

	function choose(item: MenuItem) {
		open = false;
		item.onclick();
	}
</script>

<svelte:window onkeydown={(e) => open && e.key === 'Escape' && (open = false)} />

<span class="wrap">
	<button type="button" class="trigger" class:boxed aria-label={label} aria-haspopup="menu" aria-expanded={open} onclick={(e) => (e.stopPropagation(), (open = !open))}>
		<Icon name="more" size={16} />
	</button>
	{#if open}
		<div class="backdrop" role="presentation" onclick={(e) => (e.stopPropagation(), (open = false))}></div>
		<div class="menu" role="menu" aria-label={label}>
			{#each items as item (item.label)}
				<button type="button" role="menuitem" class:danger={item.danger} onclick={(e) => (e.stopPropagation(), choose(item))}>
					<Icon name={item.icon} size={15} />{item.label}
				</button>
			{/each}
		</div>
	{/if}
</span>

<style>
	.wrap {
		position: relative;
		display: inline-flex;
	}
	.trigger {
		display: grid;
		place-items: center;
		width: 29px;
		height: 28px;
		border: 0;
		border-radius: var(--radius-md);
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
	}
	.trigger:hover {
		background: var(--bg-muted);
	}
	.trigger.boxed {
		width: 32px;
		height: 32px;
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		color: var(--icon-primary);
		box-shadow: var(--shadow-xs);
	}
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: 30;
	}
	.menu {
		position: absolute;
		right: 0;
		top: calc(100% + 4px);
		z-index: 31;
		min-width: 210px;
		display: flex;
		flex-direction: column;
		padding: 4px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
	}
	.menu button {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 34px;
		padding: 0 10px;
		border: 0;
		border-radius: var(--radius-sm);
		background: none;
		color: var(--text-primary);
		text-align: left;
		cursor: pointer;
		white-space: nowrap;
	}
	.menu button:hover,
	.menu button:focus-visible {
		background: var(--bg-muted);
		outline: none;
	}
	.menu button.danger {
		color: var(--status-red-text);
	}
</style>
