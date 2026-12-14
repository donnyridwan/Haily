<script lang="ts">
	import { toast } from './toast.svelte.js';
	import Icon from './Icon.svelte';
</script>

<div class="toaster" aria-live="polite">
	{#each toast.items as item (item.id)}
		<div class="toast" data-tone={item.tone}>
			<Icon name={item.tone === 'ok' ? 'circleCheck' : 'alert'} size={16} />
			<span>{item.text}</span>
		</div>
	{/each}
</div>

<style>
	.toaster {
		position: fixed;
		left: 50%;
		bottom: calc(84px + env(safe-area-inset-bottom));
		transform: translateX(-50%);
		z-index: 60;
		display: flex;
		flex-direction: column;
		gap: 8px;
		pointer-events: none;
	}
	.toast {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 14px;
		border-radius: var(--radius-md);
		background: var(--bg-inverse);
		color: var(--text-inverse);
		box-shadow: var(--shadow-xs);
		max-width: calc(100vw - 32px);
	}
	.toast[data-tone='error'] {
		background: var(--status-red-bg);
		color: var(--status-red-text);
	}
</style>
