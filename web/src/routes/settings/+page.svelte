<!-- /settings: the section list on phone; laptop goes straight to the first section. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { settingsSections } from '#lib/settings/sections.js';

	$effect(() => {
		if (window.matchMedia('(min-width: 761px)').matches) goto('/settings/business', { replaceState: true });
	});
</script>

<ul class="list card">
	{#each settingsSections as s (s.key)}
		<li>
			<a class="list-item" href={s.href}>
				<Icon name={s.icon} size={16} />
				<span class="list-main">{t(s.label)}</span>
				<Icon name="chevronRight" size={16} />
			</a>
		</li>
	{/each}
</ul>

<style>
	.list-item {
		min-height: 52px;
		color: var(--text-primary);
	}
	.list-item :global(svg) {
		color: var(--icon-secondary);
	}
</style>
