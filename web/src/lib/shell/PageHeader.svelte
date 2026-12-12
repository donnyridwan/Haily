<!--
  Top header of every signed-in screen: back link or title, optional count,
  right-side actions, and the notifications bell.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import NotificationBell from './NotificationBell.svelte';

	let {
		title,
		back,
		crumb,
		count,
		bell = true,
		close = false,
		children
	}: {
		title: string;
		back?: string;
		/** Parent page name: laptop shows "crumb > title" (Figma 03.5), phone keeps the back arrow. */
		crumb?: string;
		count?: number | string;
		bell?: boolean;
		/** The back link closes a flow (Figma 09.08, 09.17): X instead of an arrow. */
		close?: boolean;
		children?: Snippet;
	} = $props();
</script>

<header class="page-header">
	{#if back}
		<a class="back" class:hide-laptop={!!crumb} href={back} aria-label={t(close ? 'common.close' : 'common.back')}><Icon name={close ? 'x' : 'arrowLeft'} size={18} /></a>
		{#if crumb}
			<a class="crumb hide-phone" href={back}>{crumb}</a>
			<span class="crumb-sep hide-phone"><Icon name="chevronRight" size={14} /></span>
		{/if}
	{/if}
	<h1 class="page-title">{title}</h1>
	{#if count !== undefined && count !== ''}<span class="count">{count}</span>{/if}
	<span class="spacer"></span>
	{@render children?.()}
	{#if bell}<NotificationBell />{/if}
</header>

<style>
	.back {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		margin-left: -8px;
		border-radius: var(--radius-md);
		color: var(--icon-primary);
	}
	.back:hover {
		background: var(--bg-muted);
	}
	.crumb {
		font-size: var(--text-18);
		letter-spacing: var(--ls-18);
		color: var(--text-secondary);
		text-decoration: none;
	}
	.crumb:hover {
		color: var(--text-primary);
	}
	.crumb-sep {
		display: inline-flex;
		color: var(--icon-secondary);
	}
</style>
