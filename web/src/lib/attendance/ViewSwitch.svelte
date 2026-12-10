<!-- Attendance toolbar: view switch (Harian | Bulanan | Jadwal shift) and the view's own controls on the right. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon } from '#lib/components/index.js';
	import type { IconName } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	let { current, children }: { current: 'daily' | 'monthly' | 'schedule'; children?: Snippet } = $props();
	const views: { key: 'daily' | 'monthly' | 'schedule'; icon: IconName }[] = [
		{ key: 'daily', icon: 'clock' },
		{ key: 'monthly', icon: 'calendar' },
		{ key: 'schedule', icon: 'layers' }
	];
</script>

<div class="toolbar">
	<nav class="segments" aria-label={t('attendance.view.label')}>
		{#each views as v (v.key)}
			<a class="segment" href="/attendance?view={v.key}" aria-current={current === v.key ? 'page' : undefined}>
				<Icon name={v.icon} size={14} />{t(`attendance.view.${v.key}`)}
			</a>
		{/each}
	</nav>
	<span class="spacer"></span>
	<div class="controls">{@render children?.()}</div>
</div>

<style>
	.controls {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	@media (max-width: 760px) {
		.toolbar {
			gap: 10px;
		}
		.toolbar .spacer {
			display: none;
		}
		.segments {
			width: 100%;
		}
		.segment {
			flex: 1;
			justify-content: center;
		}
		.controls {
			width: 100%;
		}
	}
</style>
