<!-- Title row of a settings section: title + subtitle, action on the right. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, subtitle, children }: { title: string; subtitle?: string; children?: Snippet } = $props();
</script>

<div class="s-title">
	<div class="text">
		<h2>{title}</h2>
		{#if subtitle}<p>{subtitle}</p>{/if}
	</div>
	{#if children}<div class="actions">{@render children()}</div>{/if}
</div>

<style>
	.s-title {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	h2 {
		margin: 0;
		font-size: 20px;
		line-height: 28px;
		font-weight: var(--weight-medium);
	}
	p {
		margin: 0;
		color: var(--text-secondary);
	}
	.actions {
		display: flex;
		gap: 8px;
	}
	@media (max-width: 760px) {
		.s-title {
			align-items: flex-start;
		}
		/* The phone header already shows the section name. */
		h2 {
			display: none;
		}
		p {
			font-size: var(--text-13);
			line-height: var(--lh-13);
		}
	}
</style>
