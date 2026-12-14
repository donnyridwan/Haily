<!-- Employee app: one phone-width column with the bottom tab bar (Figma 34:1057). -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { employeeTabs, TabBar } from '#lib/components/index.js';

	let { children }: { children: Snippet } = $props();
	/** Sub-pages (details, forms) and the camera hide the tab bar; they have a back arrow. */
	const bare = $derived(/^\/me\/(clock|[^/]+\/.+)/.test(page.url.pathname));
</script>

<div class="employee">
	<main class="main" class:bare>
		{@render children()}
	</main>
	{#if !bare}
		<div class="tabs"><TabBar items={employeeTabs} current={page.url.pathname} /></div>
	{/if}
</div>

<style>
	.employee {
		min-height: 100dvh;
		background: var(--bg-subtle);
	}
	.main {
		max-width: 480px;
		min-height: 100dvh;
		margin: 0 auto;
		/* Tab bar height (Figma 78), growing with the phone safe area like the bar. */
		padding-bottom: calc(54px + max(24px, env(safe-area-inset-bottom)));
		background: var(--bg-surface);
		display: flex;
		flex-direction: column;
	}
	.main.bare {
		padding-bottom: 0;
	}
	.tabs {
		position: fixed;
		left: 0;
		right: 0;
		bottom: 0;
		z-index: 20;
		max-width: 480px;
		margin: 0 auto;
	}
</style>
