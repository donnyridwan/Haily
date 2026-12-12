<!--
  Modal dialog (centered) or side panel (right edge). Closes on scrim click and Escape.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';

	let {
		open = $bindable(false),
		title,
		description,
		panel = false,
		width,
		children,
		footer,
		onclose
	}: {
		open?: boolean;
		title: string;
		/** One line under the title (Figma dialogs put the explanation in the header). */
		description?: string;
		/** Side panel instead of a centered dialog. */
		panel?: boolean;
		width?: number;
		children: Snippet;
		footer?: Snippet;
		onclose?: () => void;
	} = $props();

	function close() {
		open = false;
		onclose?.();
	}
</script>

<svelte:window onkeydown={(e) => open && e.key === 'Escape' && close()} />

{#if open}
	<div class="scrim" role="presentation" onclick={close}></div>
	<div
		class="dialog"
		class:panel
		role="dialog"
		aria-modal="true"
		aria-label={title}
		style:--w={width ? `${width}px` : undefined}
	>
		<header>
			<div class="head-text">
				<h2>{title}</h2>
				{#if description}<p class="desc">{description}</p>{/if}
			</div>
			<button type="button" class="x" onclick={close} aria-label={t('common.close')}><Icon name="x" size={18} /></button>
		</header>
		<div class="body">{@render children()}</div>
		{#if footer}<footer>{@render footer()}</footer>{/if}
	</div>
{/if}

<style>
	.scrim {
		position: fixed;
		inset: 0;
		background: var(--scrim);
		z-index: 50;
	}
	.dialog {
		position: fixed;
		z-index: 51;
		left: 50%;
		top: 50%;
		transform: translate(-50%, -50%);
		width: min(var(--w, 460px), calc(100vw - 24px));
		max-height: calc(100dvh - 32px);
		display: flex;
		flex-direction: column;
		background: var(--bg-surface);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-card);
		box-shadow: var(--shadow-xs);
	}
	.dialog.panel {
		left: auto;
		right: 0;
		top: 0;
		transform: none;
		height: 100dvh;
		max-height: none;
		width: min(var(--w, 480px), 100vw);
		border-radius: 0;
		border-width: 0 0 0 1px;
	}
	header {
		display: flex;
		align-items: flex-start;
		gap: 10px;
		padding: 20px 20px 0;
	}
	.head-text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	h2 {
		margin: 0;
		font-size: 16px;
		line-height: 20px;
		font-weight: var(--weight-medium);
	}
	.desc {
		margin: 0;
		font-size: var(--text-13);
		line-height: var(--lh-13);
		color: var(--text-secondary);
	}
	.x {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		margin: -7px -7px 0 0;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
		border-radius: var(--radius-md);
	}
	.body {
		padding: 16px 20px;
		overflow: auto;
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.body:last-child {
		padding-bottom: 20px;
	}
	footer {
		display: flex;
		justify-content: flex-end;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		padding: 0 20px 20px;
	}
	/* Side panel (Figma 03.3): 56px header and 64px footer, both with a rule. */
	.panel header {
		align-items: center;
		min-height: 56px;
		padding: 0 20px;
		border-bottom: 1px solid var(--border-default);
	}
	.panel .x {
		margin: 0 -7px 0 0;
	}
	.panel .body {
		padding: 20px;
	}
	.panel footer {
		box-sizing: border-box;
		min-height: 64px;
		padding: 12px 20px;
		border-top: 1px solid var(--border-default);
	}
</style>
