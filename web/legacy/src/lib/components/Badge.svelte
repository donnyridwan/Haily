<!--
  Lencana (Figma 34:895): a small colored square + text, no background.
  The label is required: a status is never shown by color alone.
-->
<script lang="ts">
	export type BadgeTone = 'green' | 'red' | 'yellow' | 'blue' | 'gray';

	let { tone = 'gray', label }: { tone?: BadgeTone; label: string } = $props();
</script>

<span class="badge" data-tone={tone}>
	<span class="dot" aria-hidden="true"></span>
	<span class="text">{label}</span>
</span>

<style>
	.badge {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--text-body);
		font-size: var(--text-13);
		line-height: var(--lh-13);
		letter-spacing: var(--ls-13);
		white-space: nowrap;
	}
	.dot {
		width: 7px;
		height: 7px;
		border-radius: 2px;
		flex-shrink: 0;
		background: var(--icon-secondary);
	}
	[data-tone='green'] .dot {
		background: var(--status-green-text);
	}
	[data-tone='red'] .dot {
		background: var(--status-red-text);
	}
	[data-tone='yellow'] .dot {
		background: var(--status-yellow-text);
	}
	[data-tone='blue'] .dot {
		background: var(--status-blue-text);
	}
</style>
