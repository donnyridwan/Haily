<!-- 09.07: the camera was refused (or cannot open). Explains how to turn it back on. -->
<script lang="ts">
	import { Button, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';

	let {
		code,
		business,
		canSkip,
		onretry,
		onskip
	}: { code: string; business: string; canSkip: boolean; onretry: () => void; onskip: () => void } = $props();
	const denied = $derived(code === 'camera_denied');
</script>

<div class="screen">
	<div class="icon" aria-hidden="true"><span class="tile"><Icon name="cameraOff" size={28} /></span></div>
	<h2 class="title">{denied ? t('clock.denied.title') : t('clock.denied.unavailable_title')}</h2>
	<p class="lead">{denied ? t('clock.denied.text', { business }) : tError(code)}</p>
	{#if denied}
		<ol class="card list steps">
			{#each ['step1', 'step2', 'step3'] as step, i (step)}
				<li class="step"><span class="num">{i + 1}</span><span>{t(`clock.denied.${step}`)}</span></li>
			{/each}
		</ol>
	{/if}
	<span class="spacer"></span>
	<div class="actions">
		<Button size="lg" full icon="refresh" onclick={onretry}>{t('common.retry')}</Button>
		{#if canSkip}
			<Button size="lg" full variant="secondary" onclick={onskip}>{t('clock.denied.skip_photo')}</Button>
		{:else}
			<Button size="lg" full variant="secondary" href="/me">{t('clock.result.back_home')}</Button>
		{/if}
	</div>
</div>

<style>
	.screen {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 28px 20px 20px;
	}
	.icon {
		display: flex;
		justify-content: center;
		padding: 10px 0 6px;
	}
	.tile {
		display: grid;
		place-items: center;
		width: 60px;
		height: 60px;
		border-radius: 16px;
		background: var(--status-red-bg);
		color: var(--status-red-text);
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
	.steps {
		padding: 0;
	}
	.step {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
	}
	.num {
		display: grid;
		place-items: center;
		flex: none;
		width: 22px;
		height: 22px;
		border-radius: 50%;
		background: var(--bg-muted);
		color: var(--text-body);
		font-size: var(--text-11);
		font-weight: var(--weight-medium);
	}
	.actions {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
</style>
