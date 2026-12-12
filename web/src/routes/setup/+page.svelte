<!--
  First-run setup wizard (Figma 01.2–01.8). Steps 1–2 are collected here and sent
  together to POST /setup (which signs the owner in); steps 3–6 save through the
  settings/employee endpoints and can be skipped. `?step=N` resumes a step.
-->
<script lang="ts">
	import '#lib/settings/settings.css';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ApiError, post, upload } from '#lib/api/client.js';
	import { Button, Icon, toast } from '#lib/components/index.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session, type SessionInfo } from '#lib/session.svelte.js';
	import FinishScreen from './FinishScreen.svelte';
	import Step1Business from './Step1Business.svelte';
	import Step2Admin from './Step2Admin.svelte';
	import Step3Location from './Step3Location.svelte';
	import Step4Hours from './Step4Hours.svelte';
	import Step5Leave from './Step5Leave.svelte';
	import Step6Employees from './Step6Employees.svelte';
	import { rememberAlsoEmployee } from './own-employee.js';
	import type { AdminDraft, BusinessDraft } from './types.js';

	const KEYS = ['business', 'admin', 'location', 'hours', 'leave', 'employees'] as const;
	const FINISH = 7;

	let business = $state<BusinessDraft>({ name: '', timezone: 'Asia/Jakarta', logo: null, logoUrl: null });
	let admin = $state<AdminDraft>({ name: '', login: '', password: '', confirm: '', alsoEmployee: true });
	let adminError = $state<{ code: string; field?: string } | null>(null);
	let busy = $state(false);
	let sent = $state(0);
	let showLinks = $state(false);

	const needsSetup = $derived(!!session.pub?.needs_setup);
	const raw = $derived(page.url.searchParams.get('step'));
	const stateOf = (key: string) => session.info?.setup.steps.find((s) => s.key === key)?.state ?? 'todo';

	const step = $derived.by(() => {
		if (needsSetup) return raw === '2' && business.name.trim() ? 2 : 1;
		if (raw === 'done') return FINISH;
		const n = Number(raw);
		if (n >= 3 && n <= 6) return n;
		const todo = KEYS.findIndex((k, i) => i >= 2 && stateOf(k) === 'todo');
		return todo >= 0 ? todo + 1 : FINISH;
	});

	// Signed-in employees and already finished setups don't belong here (checked on arrival only,
	// so finishing the last step inside the wizard still shows the summary).
	let arrived = false;
	$effect(() => {
		if (arrived || !session.loaded) return;
		arrived = true;
		const user = session.user;
		if (needsSetup || !user) return;
		if (!user.is_admin) goto('/me', { replace: true });
		else if (session.info?.setup.complete && raw !== 'done') goto('/', { replace: true });
	});

	function go(n: number) {
		showLinks = false;
		goto(`/setup?step=${n === FINISH ? 'done' : n}`);
	}

	type StepState = 'done' | 'current' | 'upcoming';
	function railState(i: number): StepState {
		if (i === step) return 'current';
		if (i <= 2) return needsSetup ? (i < step ? 'done' : 'upcoming') : 'done';
		return stateOf(KEYS[i - 1]) === 'done' ? 'done' : 'upcoming';
	}

	async function createAccount() {
		busy = true;
		adminError = null;
		try {
			await post<SessionInfo>('/setup', {
				business_name: business.name.trim(),
				timezone: business.timezone,
				locale: i18n.locale,
				admin_name: admin.name.trim(),
				login: admin.login.trim(),
				password: admin.password
			});
			rememberAlsoEmployee(admin.alsoEmployee);
			if (business.logo) {
				await upload('/settings/business/logo', { file: business.logo }).catch((err) =>
					toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error')
				);
			}
			await session.load();
			go(3);
		} catch (err) {
			adminError = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
			if (adminError.code === 'setup.already_done') await session.load();
		} finally {
			busy = false;
		}
	}

	async function skip() {
		busy = true;
		try {
			await post(`/setup/steps/${KEYS[step - 1]}/skip`);
			await session.refresh();
			go(step + 1);
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		} finally {
			busy = false;
		}
	}

	const titles: Record<number, [string, string]> = {
		1: ['setup.business_title', 'setup.business_text'],
		2: ['setup.admin_title', 'setup.admin_text'],
		3: ['setup.location_title', 'setup.location_text'],
		4: ['setup.hours_title', 'setup.hours_text'],
		5: ['setup.leave_title', 'setup.leave_text'],
		6: ['setup.employees_title', 'setup.employees_text']
	};
	const primaryLabel = $derived(step === 6 && !showLinks ? t('setup.finish_invite') : t('common.continue'));
</script>

{#if step === FINISH}
	<FinishScreen {sent} />
{:else}
	<div class="setup">
		<aside class="rail">
			<div class="brand">
				<span class="brand-tile"><Icon name="building" size={15} /></span>
				<span class="brand-name">{t('setup.brand')}</span>
			</div>
			<div class="intro">
				<h2>{t('setup.intro_title')}</h2>
				<p>{t('setup.intro_text')}</p>
			</div>
			<ol class="steps">
				{#each KEYS as key, idx (key)}
					{@const i = idx + 1}
					{@const st = railState(i)}
					{@const linkable = !needsSetup && i >= 3}
					<li class="step {st}" aria-current={st === 'current' ? 'step' : undefined}>
						<span class="marker">
							<span class="circle">
								{#if st === 'done'}<Icon name="check" size={14} />{:else}<span class="num">{i}</span>{/if}
							</span>
							{#if i < 6}<span class="line"></span>{/if}
						</span>
						<span class="step-text">
							<span class="step-title">
								{#if linkable}<a href="/setup?step={i}">{t(`setup.step_${key}`)}</a>{:else}{t(`setup.step_${key}`)}{/if}
								{#if i <= 2}<span class="req">{t('setup.required')}</span>{/if}
							</span>
							<span class="step-sub">{t(`setup.sub_${key}`)}</span>
						</span>
					</li>
				{/each}
			</ol>
			<span class="spacer"></span>
			<p class="rail-foot"><Icon name="lock" size={13} />{t('setup.footer')}</p>
		</aside>

		<main class="main">
			<div class="top">
				<div class="progress" role="progressbar" aria-valuemin="1" aria-valuemax="6" aria-valuenow={step} aria-label={t('setup.progress_label', { n: step })}>
					{#each KEYS as key, idx (key)}
						<span class="seg" class:on={railState(idx + 1) !== 'upcoming'}></span>
					{/each}
				</div>
				<span class="counter">{step}/6</span>
				<span class="spacer"></span>
				{#if !needsSetup}
					<Button variant="ghost" href="/">{t('setup.save_later')}</Button>
				{/if}
			</div>

			<div class="isi">
				<div class="kolom">
					<div class="heading">
						<span class="tag">{step >= 3 ? t('setup.step_tag_optional', { n: step }) : t('setup.step_tag', { n: step })}</span>
						<h1>{t(titles[step][0])}</h1>
						<p>{t(titles[step][1])}</p>
					</div>
					{#if step === 1}
						<Step1Business bind:draft={business} onnext={() => go(2)} />
					{:else if step === 2}
						<Step2Admin bind:draft={admin} error={adminError} onnext={createAccount} />
					{:else if step === 3}
						<Step3Location bind:busy ondone={() => go(4)} />
					{:else if step === 4}
						<Step4Hours bind:busy ondone={() => go(5)} />
					{:else if step === 5}
						<Step5Leave bind:busy ondone={() => go(6)} />
					{:else if step === 6}
						<Step6Employees bind:busy bind:sent bind:showLinks ondone={() => go(FINISH)} onempty={skip} onlocation={() => go(3)} />
					{/if}
				</div>
			</div>

			<div class="actions">
				{#if step === 2 || step > 3}
					<Button variant="secondary" size="md" icon="arrowLeft" disabled={busy} onclick={() => go(step - 1)}>{t('common.back')}</Button>
				{/if}
				<span class="spacer"></span>
				{#if step >= 3 && !(step === 6 && showLinks)}
					<Button variant="ghost" size="md" disabled={busy} onclick={skip}>{t('setup.skip')}</Button>
				{/if}
				<Button type="submit" form="step-form" size="md" iconEnd={step === 6 && !showLinks ? 'check' : 'arrowRight'} disabled={busy}>{primaryLabel}</Button>
			</div>
		</main>
	</div>
{/if}

<style>
	.setup {
		display: flex;
		min-height: 100dvh;
		background: var(--bg-surface);
	}
	.rail {
		position: sticky;
		top: 0;
		flex: none;
		width: 340px;
		height: 100dvh;
		display: flex;
		flex-direction: column;
		padding: 28px;
		background-color: var(--bg-subtle);
		/* Dot grid from y=532 down (Figma 01.x); the top layer covers it above that line. */
		background-image:
			linear-gradient(var(--bg-subtle) 532px, transparent 532px),
			radial-gradient(var(--border-default) 1px, transparent 1px);
		background-size:
			100% 100%,
			16px 16px;
		background-position:
			0 0,
			0 532px;
		background-repeat: no-repeat, repeat;
		border-right: 1px solid var(--border-default);
		overflow: hidden;
	}
	.brand {
		display: flex;
		align-items: center;
		gap: 9px;
	}
	.brand-tile {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: var(--radius-md);
		background: var(--bg-inverse);
		color: var(--icon-inverse);
	}
	.brand-name {
		font-size: 15px;
		font-weight: var(--weight-medium);
	}
	.intro {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 40px 0 28px;
	}
	.intro h2 {
		margin: 0;
		font-size: 20px;
		line-height: 20px;
		font-weight: var(--weight-medium);
	}
	.intro p {
		margin: 0;
		font-size: var(--text-13);
		line-height: var(--lh-13);
		color: var(--text-secondary);
	}
	.steps {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.step {
		display: flex;
		gap: 12px;
	}
	.marker {
		display: flex;
		flex-direction: column;
		align-items: center;
		width: 28px;
		flex: none;
	}
	.circle {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: 14px;
		border: 1px solid var(--border-default);
		background: var(--bg-surface);
		color: var(--text-secondary);
	}
	.num {
		font-family: var(--font-mono);
		font-size: var(--text-12);
	}
	.line {
		width: 1.5px;
		height: 26px;
		background: var(--border-default);
	}
	.step.done .circle,
	.step.current .circle {
		border-color: var(--action-primary-bg);
		background: var(--action-primary-bg);
		color: var(--text-inverse);
	}
	.step.done .line {
		background: var(--action-primary-bg);
	}
	.step-text {
		display: flex;
		flex-direction: column;
		gap: 1px;
		padding-top: 4px;
	}
	.step-title {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--text-secondary);
	}
	.step-title a {
		color: inherit;
		text-decoration: none;
	}
	.step-title a:hover {
		text-decoration: underline;
	}
	.step.done .step-title {
		color: var(--text-primary);
	}
	.step.current .step-title {
		color: var(--text-primary);
		font-weight: var(--weight-medium);
	}
	.req {
		padding: 0 6px;
		border-radius: 4px;
		background: var(--bg-muted);
		color: var(--text-secondary);
		font-size: 10px;
		line-height: 16px;
		font-weight: var(--weight-medium);
	}
	.step-sub {
		font-size: var(--text-12);
		line-height: var(--lh-12);
		color: var(--text-tertiary);
	}
	.rail-foot {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.top {
		display: flex;
		align-items: center;
		gap: 14px;
		height: 64px;
		padding: 0 32px;
	}
	.progress {
		display: flex;
		gap: 4px;
	}
	.seg {
		width: 28px;
		height: 4px;
		border-radius: 2px;
		background: var(--border-default);
	}
	.seg.on {
		background: var(--icon-primary);
	}
	.counter {
		font-family: var(--font-mono);
		font-size: var(--text-12);
		color: var(--text-secondary);
	}
	.isi {
		flex: 1;
		display: flex;
		justify-content: center;
		/* Figma 01.x: the form sits in the vertical middle; `safe` keeps tall steps from clipping. */
		align-items: safe center;
		padding: 32px 24px 12px;
	}
	.kolom {
		width: 520px;
		max-width: 100%;
		display: flex;
		flex-direction: column;
		gap: 32px;
	}
	.heading {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.tag {
		padding-bottom: 6px;
		font-family: var(--font-mono);
		font-size: var(--text-11);
		line-height: 16px;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--text-secondary);
	}
	.heading h1 {
		/* Figma gives the title a 20px box; the negative margin keeps that spacing with a real line height. */
		margin: -7px 0;
		font-size: var(--text-28);
		line-height: var(--lh-28);
		font-weight: var(--weight-medium);
	}
	.heading p {
		margin: 0;
		color: var(--text-secondary);
	}
	/* Figma 01.x: setup boxes are 40px, the rest of the app uses 38px. */
	.kolom :global(:is(.input, .select)) {
		min-height: 40px;
	}
	.kolom :global(.fields) {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.actions {
		position: sticky;
		bottom: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		height: 72px;
		padding: 0 32px;
		border-top: 1px solid var(--border-subtle);
		background: var(--bg-surface);
	}
	@media (max-width: 960px) {
		.rail {
			width: 280px;
		}
	}
	@media (max-width: 760px) {
		.rail {
			display: none;
		}
		.top {
			height: 56px;
			padding: 0 16px;
			gap: 10px;
		}
		.seg {
			width: 20px;
		}
		.isi {
			align-items: flex-start;
			padding: 8px 16px 24px;
		}
		.kolom {
			gap: 24px;
		}
		.heading h1 {
			font-size: var(--text-24);
			line-height: var(--lh-24);
		}
		.actions {
			height: 64px;
			padding: 0 16px;
		}
	}
</style>
