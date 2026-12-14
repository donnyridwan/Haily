<script lang="ts">
	import { Icon as Lucide } from '@lucide/svelte';
	import { icons, legacyNodes, type IconName } from './icons.js';

	let {
		name,
		size = 16,
		label
	}: {
		name: IconName;
		size?: number;
		/** Accessible name. Leave empty for decorative icons next to visible text. */
		label?: string;
	} = $props();

	const Component = $derived(icons[name]);
	const node = $derived(legacyNodes[name]);
	const attrs = $derived({
		size,
		strokeWidth: 1.75,
		color: 'currentColor',
		'aria-hidden': label ? undefined : ('true' as const),
		'aria-label': label,
		role: label ? 'img' : undefined,
		class: 'icon',
		focusable: 'false' as const
	});
</script>

{#if node}
	<Lucide {...attrs} iconNode={node} />
{:else}
	<Component {...attrs} />
{/if}
