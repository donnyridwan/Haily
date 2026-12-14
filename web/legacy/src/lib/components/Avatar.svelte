<!-- Round avatar: photo when there is one, otherwise initials on a tint. -->
<script lang="ts">
	import { initials } from '#lib/session.svelte.js';

	let { name, src, size = 24 }: { name: string; src?: string | null; size?: number } = $props();
	const tints = ['--tint-blue', '--tint-green', '--tint-purple', '--tint-red'];
	const tint = $derived(tints[[...name].reduce((a, c) => a + c.charCodeAt(0), 0) % tints.length]);
</script>

<span class="avatar" style:width="{size}px" style:height="{size}px" style:background="var({tint})" style:font-size="{Math.max(9, Math.min(size * 0.38, 10 + size * 0.1))}px">
	{#if src}<img {src} alt="" />{:else}{initials(name)}{/if}
</span>

<style>
	.avatar {
		display: inline-grid;
		place-items: center;
		flex: none;
		border-radius: 50%;
		overflow: hidden;
		color: var(--text-body);
		font-weight: var(--weight-medium);
	}
	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
</style>
