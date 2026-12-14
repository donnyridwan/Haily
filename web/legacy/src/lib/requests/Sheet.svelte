<!--
  Bottom sheet (phone). With `dialogOnLaptop` it becomes a centered dialog on wide screens.
  Closes on scrim tap and Escape.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	let {
		open = $bindable(false),
		title,
		subtitle,
		dialogOnLaptop = false,
		children,
		onclose
	}: { open?: boolean; title: string; subtitle?: string; dialogOnLaptop?: boolean; children: Snippet; onclose?: () => void } = $props();

	function close() {
		open = false;
		onclose?.();
	}
	function focusOnMount(node: HTMLElement) {
		const target = node.querySelector<HTMLElement>('[autofocus], textarea, input') ?? node;
		target.focus();
	}
</script>

<svelte:window onkeydown={(e) => open && e.key === 'Escape' && close()} />

{#if open}
	<div class="scrim" role="presentation" onclick={close}></div>
	<div class="sheet" class:dialog={dialogOnLaptop} role="dialog" aria-modal="true" aria-label={title} tabindex="-1" use:focusOnMount>
		<span class="handle" aria-hidden="true"></span>
		<header>
			<div class="titles">
				<h2>{title}</h2>
				{#if subtitle}<p class="sub">{subtitle}</p>{/if}
			</div>
			<button type="button" class="x" onclick={close} aria-label={t('common.close')}><Icon name="x" size={18} /></button>
		</header>
		<div class="body">{@render children()}</div>
	</div>
{/if}

<style>
	.scrim {
		position: fixed;
		inset: 0;
		background: var(--scrim);
		z-index: 50;
	}
	.sheet {
		position: fixed;
		z-index: 51;
		left: 0;
		right: 0;
		bottom: 0;
		max-width: 480px;
		margin: 0 auto;
		max-height: calc(100dvh - 40px);
		overflow: auto;
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 10px 16px 28px;
		background: var(--bg-surface);
		border-radius: var(--radius-dialog) var(--radius-dialog) 0 0;
		box-shadow: var(--shadow-xs);
		outline: none;
	}
	.handle {
		align-self: center;
		width: 36px;
		height: 4px;
		border-radius: 2px;
		background: var(--border-default);
	}
	header {
		display: flex;
		align-items: flex-start;
		gap: 10px;
	}
	.titles {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}
	h2 {
		margin: 0;
		font-size: 17px;
		line-height: 24px;
		font-weight: var(--weight-medium);
	}
	.sub {
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.x {
		display: none;
		place-items: center;
		width: 28px;
		height: 28px;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
		border-radius: var(--radius-md);
	}
	.body {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	@media (min-width: 761px) {
		.sheet.dialog {
			left: 50%;
			top: 50%;
			bottom: auto;
			right: auto;
			transform: translate(-50%, -50%);
			width: min(460px, calc(100vw - 24px));
			padding: 20px;
			gap: 16px;
			border: 1px solid var(--border-default);
			border-radius: var(--radius-card);
		}
		.sheet.dialog .handle {
			display: none;
		}
		.sheet.dialog .x {
			display: grid;
		}
		.sheet.dialog .body {
			gap: 16px;
		}
	}
</style>
