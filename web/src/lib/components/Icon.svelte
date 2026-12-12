<script lang="ts">
	import { icons, type IconName } from './icons.js';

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
	// Figma's ikon/key is Lucide's key mirrored (ring bottom-left).
	const mirrored = $derived(name === 'key');
</script>

<Component
	{size}
	strokeWidth={1.75}
	color="currentColor"
	aria-hidden={label ? undefined : 'true'}
	aria-label={label}
	role={label ? 'img' : undefined}
	class="icon"
	style={mirrored ? 'transform: scaleX(-1)' : undefined}
	focusable="false"
/>
