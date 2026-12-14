<!-- "Selesaikan setup" (Figma 02.2): the six setup steps with what is used until each is set. -->
<script lang="ts">
	import { Button, Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Step } from './types.js';

	let { steps }: { steps: Step[] } = $props();
	const done = $derived(steps.filter((s) => s.done).length);
</script>

<section class="card box">
	<header class="head">
		<Icon name="settings" size={16} />
		<h2>{t('home.finish_setup')}</h2>
		<span class="spacer"></span>
		<span class="hint">{t('home.setup_done_of', { n: done, total: steps.length })}</span>
	</header>
	<div class="progress-wrap">
		<span class="progress" role="progressbar" aria-valuemin={0} aria-valuemax={steps.length} aria-valuenow={done} aria-label={t('home.finish_setup')}>
			<span style:width="{(done * 100) / Math.max(1, steps.length)}%"></span>
		</span>
	</div>
	<ul class="steps">
		{#each steps as s (s.key)}
			<li class:done={s.done}>
				<span class="state"><Icon name={s.done ? 'circleCheck' : 'circleDash'} size={18} /></span>
				<span class="text">
					<span class="title">{s.title}</span>
					<span class="sub">{s.sub}</span>
				</span>
				<span class="sr-only">{s.done ? t('home.step_done') : t('home.step_todo')}</span>
				{#if !s.done && s.href}<Button variant="secondary" size="sm" href={s.href}>{t('home.set_up_now')}</Button>{/if}
			</li>
		{/each}
	</ul>
</section>

<style>
	.box {
		overflow: hidden;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 48px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border-subtle);
	}
	h2 {
		margin: 0;
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	.progress-wrap {
		padding: 14px 16px 6px;
	}
	.progress {
		display: block;
		height: 6px;
		border-radius: 3px;
		background: var(--bg-muted);
		overflow: hidden;
	}
	.progress span {
		display: block;
		height: 100%;
		background: var(--chart-line);
	}
	.steps {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.steps li {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 56px;
		padding: 6px 16px;
	}
	.steps li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.state {
		display: grid;
		color: var(--icon-primary);
	}
	.done .state {
		color: var(--status-green-text);
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.title {
		font-weight: var(--weight-medium);
	}
	.done .title {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.sub {
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
</style>
