<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import { theme, type ThemePreference } from '#lib/theme/theme.svelte.js';
	import SegmentedControl from './SegmentedControl.svelte';

	const options = $derived([
		{ value: 'light' as ThemePreference, label: t('theme.light'), icon: 'sun' as const },
		{ value: 'dark' as ThemePreference, label: t('theme.dark'), icon: 'moon' as const },
		{ value: 'system' as ThemePreference, label: t('theme.system'), icon: 'monitor' as const }
	]);
</script>

<SegmentedControl
	label={t('theme.label')}
	{options}
	value={theme.preference}
	onchange={(v) => theme.set(v)}
/>
