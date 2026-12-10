<!--
  Clock-in selfie. Photos are deleted after the retention period; the server then
  answers `attendance.photo_deleted`, shown here as a word instead of a broken image.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';

	let {
		src,
		has,
		alt,
		width = 72,
		height = 74,
		compact = false,
		children
	}: { src: string; has: boolean; alt: string; width?: number | string; height?: number | string; compact?: boolean; children?: Snippet } = $props();

	let failed = $state<string | null>(null);
	$effect(() => {
		void src;
		failed = null;
	});

	async function onerror() {
		try {
			const res = await fetch(src, { credentials: 'same-origin' });
			const body = await res.json().catch(() => null);
			failed = body?.error?.code ?? 'unknown';
		} catch {
			failed = 'network';
		}
	}
	const size = (v: number | string) => (typeof v === 'number' ? `${v}px` : v);
	const message = $derived(!has || failed === 'attendance.photo_deleted' ? t('attendance.detail.photo_deleted') : failed ? tError(failed) : '');
</script>

<div class="thumb" style:width={size(width)} style:height={size(height)}>
	{#if has && !failed}
		<img {src} {alt} {onerror} />
	{:else}
		<div class="gone" title={message}>
			<Icon name="cameraOff" size={compact ? 16 : 20} />
			{#if !compact}<span>{message}</span>{:else}<span class="sr">{message}</span>{/if}
		</div>
	{/if}
	{@render children?.()}
</div>

<style>
	.thumb {
		position: relative;
		flex: none;
		border-radius: var(--radius-md);
		overflow: hidden;
		background: var(--bg-muted);
	}
	img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.gone {
		height: 100%;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 6px;
		text-align: center;
		color: var(--text-secondary);
		font-size: var(--text-11);
		line-height: 1.3;
	}
	.sr {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
</style>
