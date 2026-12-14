<!--
  Clock in/out: permission explainer (first time) → live front camera + GPS →
  POST /me/clock → recorded (09.09) or recorded with a flag (09.10).
  The time on screen and on the record is always the server's.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { ApiError, get, upload } from '#lib/api/client.js';
	import { Button, Camera, Icon } from '#lib/components/index.js';
	import { formatTime, i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import ClockDenied from '#lib/attendance/ClockDenied.svelte';
	import ClockExplain from '#lib/attendance/ClockExplain.svelte';
	import ClockResult from '#lib/attendance/ClockResult.svelte';
	import { formatMeters, getMockFlag, getPosition, placeCheck, type PositionResult } from '#lib/attendance/clock.js';
	import { ServerClock } from '#lib/attendance/server-clock.svelte.js';
	import type { ClockResult as Result, Today } from '#lib/attendance/types.js';

	const READY_KEY = 'haily.clock.ready';
	type Step = 'loading' | 'explain' | 'camera' | 'denied' | 'sending' | 'failed' | 'done';

	const clock = new ServerClock();
	let step = $state<Step>('loading');
	let today = $state<Today | null>(null);
	let loadError = $state<string | null>(null);
	let cameraCode = $state('camera_denied');
	let cameraKey = $state(0);
	let position = $state<PositionResult | null>(null);
	let positionTask: Promise<PositionResult> | null = null;
	let photo = $state<Blob | null>(null);
	let photoUrl = $state<string | null>(null);
	let sendError = $state<string | null>(null);
	let result = $state<Result | null>(null);

	const action = $derived<'in' | 'out'>(today?.next_action === 'out' ? 'out' : 'in');
	const title = $derived(t(action === 'out' ? 'clock.title_out' : 'clock.title_in'));
	const business = $derived(session.info?.business.name ?? '');
	const retention = $derived(today?.rules.photo_retention_days ?? 90);
	const check = $derived(position?.ok && today ? placeCheck(position.fix, today.location) : null);

	async function load() {
		loadError = null;
		try {
			const sent = Date.now();
			const data = await get<Today>('/me/today');
			clock.sync(data.server_time, sent);
			today = data;
			if (data.next_action === 'done') return goto('/me', { replace: true });
			step = localStorage.getItem(READY_KEY) === '1' ? 'camera' : 'explain';
			if (step === 'camera') locate();
		} catch (e) {
			loadError = e instanceof ApiError ? e.code : 'unknown';
		}
	}

	/** Location is asked only now, when the employee is clocking in. */
	function locate() {
		position = null;
		positionTask = getPosition().then((p) => (position = p));
	}

	function start() {
		localStorage.setItem(READY_KEY, '1');
		step = 'camera';
		locate();
	}

	function onCameraError(code: string) {
		cameraCode = code;
		step = 'denied';
	}

	function retryCamera() {
		cameraKey++;
		step = 'camera';
		if (!position?.ok) locate();
	}

	function onPhoto(blob: Blob, url: string) {
		if (photoUrl) URL.revokeObjectURL(photoUrl);
		photo = blob;
		photoUrl = url;
		send();
	}

	async function send() {
		step = 'sending';
		sendError = null;
		const pos = position ?? (await (positionTask ?? getPosition()));
		try {
			result = await upload<Result>('/me/clock', {
				action,
				lat: pos.ok ? pos.fix.lat : null,
				lng: pos.ok ? pos.fix.lng : null,
				accuracy: pos.ok ? pos.fix.accuracy : null,
				mock: getMockFlag(),
				file: photo
			});
			step = 'done';
		} catch (e) {
			sendError = e instanceof ApiError ? e.code : 'unknown';
			step = 'failed';
		}
	}

	function retake() {
		photo = null;
		cameraKey++;
		step = 'camera';
	}

	onMount(() => {
		load();
		const stop = clock.start();
		return () => {
			stop();
			if (photoUrl) URL.revokeObjectURL(photoUrl);
		};
	});

	const finished = $derived(sendError === 'attendance.already_clocked_in' || sendError === 'attendance.already_clocked_out');
</script>

{#if step !== 'done'}
	<header class="sub-header">
		<a href="/me" class="lead-icon" aria-label={t(step === 'camera' ? 'clock.close' : 'common.back')}>
			<Icon name={step === 'camera' ? 'x' : 'arrowLeft'} size={20} />
		</a>
		<h1>{title}</h1>
	</header>
{/if}

{#if loadError}
	<div class="pad stack">
		<div class="note" data-tone="red" role="alert"><Icon name="alert" size={16} /><span>{tError(loadError)}</span></div>
		<Button size="lg" full onclick={load}>{t('common.retry')}</Button>
	</div>
{:else if step === 'loading' || !today}
	<div class="pad hint" aria-busy="true">{t('common.loading')}</div>
{:else if step === 'explain'}
	<ClockExplain {business} {retention} oncontinue={start} />
{:else if step === 'denied'}
	<ClockDenied code={cameraCode} {business} canSkip={!today.rules.require_selfie} onretry={retryCamera} onskip={send} />
{:else if step === 'camera'}
	<div class="pad camera-step">
		<div class="cam">
			{#key cameraKey}
				<Camera onphoto={onPhoto} onerror={onCameraError} />
			{/key}
			<span class="time-chip"><Icon name="clock" size={13} />{t('clock.camera.server_time', { time: formatTime(clock.now, today.timezone) })}</span>
			<span class="hint-pill">{t('clock.camera.hint')}</span>
		</div>
		<div class="card loc" aria-live="polite">
			{#if !position}
				<span class="loc-icon"><Icon name="mapPin" size={16} /></span>
				<span class="loc-text"><span class="medium">{t('clock.loc.locating')}</span><span class="small muted">{t('clock.loc.locating_sub')}</span></span>
			{:else if position.ok}
				<span class="loc-icon" data-tone={check && !check.inside ? 'yellow' : 'green'}><Icon name="mapPin" size={16} /></span>
				<span class="loc-text">
					{#if check}
						<span class="medium">{t(check.inside ? 'clock.loc.inside' : 'clock.loc.outside', { place: today.location.name })}</span>
						<span class="small muted"
							>{t('clock.loc.detail', { distance: formatMeters(check.distance, i18n.locale), accuracy: formatMeters(position.fix.accuracy, i18n.locale) })}</span
						>
					{:else}
						<span class="medium">{t('clock.loc.found')}</span>
						<span class="small muted">{t('clock.loc.accuracy', { accuracy: formatMeters(position.fix.accuracy, i18n.locale) })}</span>
					{/if}
				</span>
			{:else}
				<span class="loc-icon" data-tone="red"><Icon name="mapPinOff" size={16} /></span>
				<span class="loc-text">
					<span class="medium">{t(position.code === 'location_denied' ? 'clock.loc.denied' : 'clock.loc.unavailable')}</span>
					<span class="small muted">{t('clock.loc.none_text')}</span>
				</span>
				<Button variant="secondary" onclick={locate}>{t('common.retry')}</Button>
			{/if}
		</div>
	</div>
{:else if step === 'sending'}
	<div class="pad center" aria-busy="true">
		{#if photoUrl}<img class="preview" src={photoUrl} alt={t('clock.result.photo_alt')} />{/if}
		<p class="medium">{t('clock.sending')}</p>
	</div>
{:else if step === 'failed'}
	<div class="pad center">
		{#if photoUrl}<img class="preview" src={photoUrl} alt={t('clock.result.photo_alt')} />{/if}
		<h2 class="fail-title">{t('clock.failed')}</h2>
		<p class="muted" role="alert">{tError(sendError)}</p>
		<span class="spacer"></span>
		{#if finished}
			<Button size="lg" full href="/me">{t('clock.result.back_home')}</Button>
		{:else}
			<Button size="lg" full icon="refresh" onclick={send}>{t('clock.send_again')}</Button>
			<Button size="lg" full variant="secondary" icon="camera" onclick={retake}>{t('clock.retake')}</Button>
		{/if}
	</div>
{:else if step === 'done' && result}
	<ClockResult {result} {today} {action} {photoUrl} name={(session.user?.name ?? '').split(' ')[0]} />
{/if}

<style>
	.sub-header {
		display: flex;
		align-items: center;
		gap: 10px;
		height: 52px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border-default);
		background: var(--bg-surface);
	}
	.sub-header h1 {
		margin: 0;
		font-size: 17px;
		font-weight: var(--weight-medium);
	}
	.lead-icon {
		display: grid;
		place-items: center;
		width: 32px;
		height: 32px;
		margin-left: -6px;
		border-radius: var(--radius-md);
		color: var(--icon-primary);
	}
	.pad {
		padding: 16px;
	}
	.camera-step {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.cam {
		position: relative;
	}
	.time-chip {
		position: absolute;
		top: 12px;
		left: 12px;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 8px;
		border-radius: 6px;
		background: var(--bg-surface);
		color: var(--text-primary);
		font-family: var(--font-mono);
		font-size: var(--text-11);
	}
	.hint-pill {
		position: absolute;
		left: 50%;
		bottom: 92px;
		transform: translateX(-50%);
		padding: 5px 10px;
		border-radius: 999px;
		background: var(--bg-inverse);
		color: var(--text-inverse);
		font-size: var(--text-12);
		font-weight: var(--weight-medium);
		white-space: nowrap;
	}
	.loc {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px;
	}
	.loc-icon {
		display: grid;
		place-items: center;
		flex: none;
		width: 32px;
		height: 32px;
		border-radius: var(--radius-md);
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.loc-icon[data-tone='green'] {
		background: var(--status-green-bg);
		color: var(--status-green-text);
	}
	.loc-icon[data-tone='yellow'] {
		background: var(--status-yellow-bg);
		color: var(--status-yellow-text);
	}
	.loc-icon[data-tone='red'] {
		background: var(--status-red-bg);
		color: var(--status-red-text);
	}
	.loc-text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.center {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		text-align: center;
	}
	.preview {
		width: 160px;
		height: 200px;
		object-fit: cover;
		border-radius: var(--radius-card);
		margin-top: 24px;
	}
	.fail-title {
		margin: 0;
		font-size: 22px;
		font-weight: var(--weight-medium);
	}
</style>
