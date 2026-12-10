<!-- 09.06: why the camera and location are needed, shown before the first clock-in. -->
<script lang="ts">
	import { Button, Icon } from '#lib/components/index.js';
	import type { IconName } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	let { business, retention, oncontinue }: { business: string; retention: number; oncontinue: () => void } = $props();

	const rows: { icon: IconName; title: string; text: () => string }[] = [
		{ icon: 'camera', title: 'clock.explain.camera_title', text: () => t('clock.explain.camera_text') },
		{ icon: 'mapPin', title: 'clock.explain.location_title', text: () => t('clock.explain.location_text') },
		{ icon: 'clock', title: 'clock.explain.storage_title', text: () => t('clock.explain.storage_text', { business, n: retention }) }
	];
</script>

<div class="screen">
	<div class="icons" aria-hidden="true">
		<span class="tile"><Icon name="camera" size={26} /></span>
		<span class="tile"><Icon name="mapPin" size={26} /></span>
	</div>
	<h2 class="title">{t('clock.explain.title')}</h2>
	<p class="lead">{t('clock.explain.lead')}</p>
	<ul class="card list">
		{#each rows as row (row.icon)}
			<li class="row-item">
				<Icon name={row.icon} size={18} />
				<span class="text">
					<span class="medium">{t(row.title)}</span>
					<span class="hint">{row.text()}</span>
				</span>
			</li>
		{/each}
	</ul>
	<span class="spacer"></span>
	<Button size="lg" full onclick={oncontinue}>{t('clock.explain.allow')}</Button>
</div>

<style>
	.screen {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 28px 20px 20px;
	}
	.icons {
		display: flex;
		justify-content: center;
		gap: 14px;
		padding: 10px 0 6px;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 56px;
		height: 56px;
		border-radius: 16px;
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.title {
		margin: 0;
		font-size: 22px;
		line-height: 1.3;
		font-weight: var(--weight-medium);
	}
	.lead {
		margin: 0;
		color: var(--text-body);
	}
	.row-item {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 12px 14px;
		color: var(--icon-primary);
	}
	.text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		color: var(--text-primary);
	}
</style>
