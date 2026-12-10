<!--
  First screen of the Android app: connect this phone to the business server by
  scanning the invite QR code, pasting the invite link, or typing the address.
-->
<script lang="ts">
	import { onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { app, serverFromInput } from '#lib/app/native.svelte.js';
	import AuthLayout from '#lib/auth/AuthLayout.svelte';
	import { Button, Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';

	type Detector = { detect(src: HTMLVideoElement): Promise<{ rawValue: string }[]> };
	const Barcode = (globalThis as { BarcodeDetector?: new (o: { formats: string[] }) => Detector }).BarcodeDetector;

	let address = $state('');
	let error = $state<string | null>(null);
	let busy = $state(false);
	let scanning = $state(false);
	let video = $state<HTMLVideoElement>();
	let stream: MediaStream | null = null;
	let timer: ReturnType<typeof setInterval> | undefined;

	async function connect(input: string) {
		error = null;
		const target = serverFromInput(input);
		if (!target) return void (error = 'connect.bad_address');
		busy = true;
		try {
			const res = await fetch(`${target.server}/api/v1/public/info`, { credentials: 'omit' });
			if (!res.ok) throw new Error();
			await app.save(target.server, null);
			session.loaded = false;
			await session.load();
			await goto(target.invite ?? '/login', { replaceState: true });
		} catch {
			error = 'connect.unreachable';
		} finally {
			busy = false;
		}
	}

	async function paste() {
		try {
			address = (await navigator.clipboard.readText()).trim();
			if (address) connect(address);
		} catch {
			error = 'connect.paste_failed';
		}
	}

	async function scan() {
		if (!Barcode) return;
		error = null;
		try {
			stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' }, audio: false });
			scanning = true;
			await Promise.resolve();
			if (!video) return;
			video.srcObject = stream;
			await video.play();
			const detector = new Barcode({ formats: ['qr_code'] });
			timer = setInterval(async () => {
				if (!video) return;
				const codes = await detector.detect(video).catch(() => []);
				if (codes[0]?.rawValue) {
					stopScan();
					address = codes[0].rawValue;
					connect(address);
				}
			}, 400);
		} catch {
			stopScan();
			error = 'connect.camera_failed';
		}
	}

	function stopScan() {
		clearInterval(timer);
		stream?.getTracks().forEach((tr) => tr.stop());
		stream = null;
		scanning = false;
	}
	onDestroy(stopScan);
</script>

<AuthLayout title={t('connect.title')} lead={t('connect.lead')}>
	<div class="form">
		{#if scanning}
			<!-- svelte-ignore a11y_media_has_caption -->
			<video bind:this={video} playsinline muted class="scanner"></video>
			<Button variant="secondary" full onclick={stopScan}>{t('common.cancel')}</Button>
		{:else}
			{#if Barcode}
				<Button size="lg" full icon="camera" onclick={scan}>{t('connect.scan')}</Button>
			{/if}
			<Button variant="secondary" size="lg" full icon="copy" onclick={paste}>{t('connect.paste')}</Button>
			<form
				class="stack"
				onsubmit={(e) => {
					e.preventDefault();
					connect(address);
				}}
			>
				<label class="field">
					<span class="label">{t('connect.address')}</span>
					<input class="input" bind:value={address} inputmode="url" autocomplete="url" placeholder="hris.usahamu.id" required />
					<span class="help">{t('connect.address_help')}</span>
				</label>
				{#if error}<p class="field-error" role="alert">{t(error)}</p>{/if}
				<Button type="submit" variant="gray" full disabled={busy}>{t('connect.connect')}</Button>
			</form>
		{/if}
	</div>
	{#snippet footer()}<Icon name="lock" size={13} />{t('connect.footer')}{/snippet}
</AuthLayout>

<style>
	.form {
		width: 100%;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.scanner {
		width: 100%;
		aspect-ratio: 1;
		object-fit: cover;
		border-radius: var(--radius-card);
		background: var(--bg-inverse);
	}
</style>
