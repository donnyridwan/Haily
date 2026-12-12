<!-- 01.8 Setup done: summary of the six steps; skipped ones link back to their step. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { get } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { formatHM } from '#lib/format.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { daysSummary, tzShort } from '#lib/settings/logic.js';
	import type { BusinessSettings, Location, WorkDay } from '#lib/settings/types.js';
	import type { Manifest } from '#lib/app/native.svelte.js';

	let { sent = 0 }: { sent?: number } = $props();

	let biz = $state<BusinessSettings | null>(null);
	let locations = $state<Location[]>([]);
	let days = $state<WorkDay[]>([]);
	let employees = $state(0);
	let installOpen = $state(false);
	let apkUrl = $state<string | null>(null);

	onMount(() => {
		get<BusinessSettings>('/settings/business').then((b) => (biz = b)).catch(() => {});
		get<Location[]>('/locations').then((l) => (locations = l)).catch(() => {});
		get<WorkDay[]>('/work-hours').then((d) => (days = d)).catch(() => {});
		get<unknown[]>('/employees').then((e) => (employees = e.length)).catch(() => {});
		get<Manifest>('/app/manifest').then((m) => (apkUrl = m.apk_url)).catch(() => {});
	});

	const setup = $derived(session.info?.setup);
	const stateOf = (key: string) => setup?.steps.find((s) => s.key === key)?.state ?? 'todo';
	const STEP: Record<string, number> = { location: 3, hours: 4, leave: 5, employees: 6 };

	const rows = $derived.by(() => {
		const name = session.info?.business.name ?? '';
		const work = days.filter((d) => d.is_workday);
		const first = work[0];
		const loc = locations[0];
		return [
			{ key: 'business', value: `${name} · ${tzShort(session.tz)}` },
			{ key: 'admin', value: session.user?.name ?? '' },
			{ key: 'location', value: loc ? t('setup.location_value', { name: loc.name, radius: loc.radius_m }) : '' },
			{
				key: 'hours',
				value: first
					? `${daysSummary(
							work.map((d) => d.weekday),
							(d) => t(`weekday_short.${d}`)
						)}, ${formatHM(first.start_min)}–${formatHM(first.end_min)}`
					: ''
			},
			{
				key: 'leave',
				value:
					stateOf('leave') === 'done'
						? t('setup.leave_value', { n: biz?.default_leave_days ?? 12 })
						: t('setup.leave_skipped', { n: biz?.default_leave_days ?? 12 })
			},
			{
				key: 'employees',
				value: sent > 0 ? t('setup.invites_sent', { n: sent }) : employees > 0 ? t('setup.employees_value', { n: employees }) : ''
			}
		].map((r) => ({ ...r, done: ['business', 'admin'].includes(r.key) || stateOf(r.key) === 'done' }));
	});

	async function copyAddress() {
		try {
			await navigator.clipboard.writeText(location.origin);
			toast.show(t('common.copied'));
		} catch {
			toast.show(tError('unknown'), 'error');
		}
	}
</script>

<div class="done-page">
	<div class="card">
		<span class="badge" aria-hidden="true"><Icon name="check" size={26} /></span>
		<div class="titles">
			<h1>{t('setup.done_title', { name: session.info?.business.name ?? '' })}</h1>
			<p>{setup?.complete ? t('setup.done_text_all') : t('setup.done_text', { done: setup?.done ?? 0, total: setup?.total ?? 6 })}</p>
		</div>
		<ul class="summary">
			{#each rows as r (r.key)}
				<li>
					<span class="dot" class:on={r.done}>{#if r.done}<Icon name="check" size={11} />{/if}</span>
					<span class="what">{t(`setup.step_${r.key}`)}</span>
					<span class="value ellipsis">{r.value || (r.done ? '' : t('setup.skipped'))}</span>
					{#if !r.done}<a class="later" href="/setup?step={STEP[r.key]}">{t('setup.set_later')}</a>{/if}
				</li>
			{/each}
		</ul>
		<div class="actions">
			<Button variant="secondary" size="lg" icon="smartphone" full onclick={() => (installOpen = true)}>{t('setup.install')}</Button>
			<Button size="lg" iconEnd="arrowRight" full href="/">{t('setup.go_home')}</Button>
		</div>
	</div>
</div>

<Dialog bind:open={installOpen} title={t('setup.install')} width={440}>
	<p class="install-text">{t('setup.install_text')}</p>
	<div class="addr">
		<code>{location.origin}</code>
		<Button variant="secondary" icon="copy" onclick={copyAddress}>{t('common.copy')}</Button>
	</div>
	{#if apkUrl}
		<p class="install-text">{t('setup.install_apk')}</p>
		<Button href={apkUrl} variant="secondary" full icon="download">{t('auth.app_download')}</Button>
	{/if}
</Dialog>

<style>
	.done-page {
		min-height: 100dvh;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
		background-color: var(--bg-subtle);
		background-image: radial-gradient(var(--border-default) 1px, transparent 1px);
		background-size: 16px 16px;
	}
	.card {
		width: 100%;
		max-width: 540px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 22px;
		padding: 36px 36px 28px;
		border-radius: var(--radius-dialog);
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		box-shadow: var(--shadow-xs);
	}
	.badge {
		display: grid;
		place-items: center;
		width: 56px;
		height: 56px;
		border-radius: 50%;
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
		box-shadow: var(--shadow-xs);
	}
	.titles {
		display: flex;
		flex-direction: column;
		gap: 6px;
		text-align: center;
	}
	h1 {
		/* Figma 01.8 gives the title a 20px box; the negative margin keeps that spacing. */
		margin: -5px 0;
		font-size: 22px;
		line-height: 30px;
		font-weight: var(--weight-medium);
	}
	.titles p {
		margin: 0;
		color: var(--text-secondary);
	}
	.summary {
		width: 100%;
		list-style: none;
		margin: 0;
		padding: 0;
		border: 1px solid var(--border-default);
		border-radius: 10px;
	}
	.summary li {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 40px;
		padding: 0 14px;
		font-size: var(--text-13);
	}
	.summary li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.dot {
		display: grid;
		place-items: center;
		flex: none;
		width: 18px;
		height: 18px;
		border-radius: 50%;
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
	}
	.dot.on {
		border-color: var(--action-primary-bg);
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
	}
	.what {
		flex: none;
		width: 100px;
		font-weight: var(--weight-medium);
	}
	.value {
		flex: 1;
		min-width: 0;
		color: var(--text-secondary);
	}
	.later {
		flex: none;
		padding: 2px 8px;
		border-radius: 6px;
		background: var(--bg-muted);
		color: var(--text-body);
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
		text-decoration: none;
	}
	.actions {
		display: flex;
		gap: 10px;
		width: 100%;
	}
	.actions :global(.btn) {
		flex: 1;
		height: 40px;
	}
	.install-text {
		margin: 0;
	}
	.addr {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 6px 6px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-subtle);
	}
	code {
		flex: 1;
		min-width: 0;
		overflow-x: auto;
		font-family: var(--font-mono);
		font-size: var(--text-13);
	}
	@media (max-width: 760px) {
		.card {
			padding: 28px 18px 20px;
		}
		.actions {
			flex-direction: column-reverse;
		}
		.what {
			width: 84px;
		}
	}
</style>
