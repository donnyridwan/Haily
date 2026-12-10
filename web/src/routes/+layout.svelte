<script lang="ts">
	import '#lib/theme/base.css';
	import { i18n } from '#lib/i18n/index.svelte.js';
	import { theme } from '#lib/theme/theme.svelte.js';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	i18n.init();
	$effect(() => theme.init());

	$effect(() => {
		document.documentElement.dataset.theme = theme.resolved;
	});
	$effect(() => {
		document.documentElement.lang = i18n.locale;
	});
</script>

{@render children()}
