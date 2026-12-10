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
		count,
		bell = true,
		children
	}: { title: string; back?: string; count?: number | string; bell?: boolean; children?: Snippet } = $props();
</script>

<header class="page-header">
	{#if back}
		<a class="back" href={back} aria-label={t('common.back')}><Icon name="arrowLeft" size={18} /></a>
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
</style>
