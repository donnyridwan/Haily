<script lang="ts">
	import { i18n, t, type Locale } from '#lib/i18n/index.svelte.js';
	import SegmentedControl from './SegmentedControl.svelte';

	const options = $derived([
		{ value: 'id' as Locale, label: t('language.id') },
		{ value: 'en' as Locale, label: t('language.en') }
	]);
</script>

<SegmentedControl
	label={t('language.label')}
	{options}
	value={i18n.locale}
	onchange={(v) => i18n.set(v)}
/>
