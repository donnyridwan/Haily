<!--
  Live front camera only (no gallery). The photo is downscaled to about 720 px
  on the longest side and sent as JPEG; the server re-encodes it and drops EXIF.
-->
<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import Icon from './Icon.svelte';

	let { onphoto, onerror }: { onphoto: (blob: Blob, url: string) => void; onerror: (code: string) => void } = $props();

	let video: HTMLVideoElement;
	let stream: MediaStream | null = null;
	let ready = $state(false);

	onMount(async () => {
		if (!navigator.mediaDevices?.getUserMedia) return onerror(window.isSecureContext ? 'camera_unavailable' : 'camera_https');
		try {
			stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'user', width: { ideal: 960 } }, audio: false });
			video.srcObject = stream;
			await video.play();
			ready = true;
		} catch (e) {
			onerror((e as DOMException)?.name === 'NotAllowedError' ? 'camera_denied' : 'camera_unavailable');
		}
	});
	onDestroy(() => stream?.getTracks().forEach((tr) => tr.stop()));

	function capture() {
		const max = 720;
		const scale = Math.min(1, max / Math.max(video.videoWidth, video.videoHeight));
		const canvas = document.createElement('canvas');
		canvas.width = Math.round(video.videoWidth * scale);
		canvas.height = Math.round(video.videoHeight * scale);
		const ctx = canvas.getContext('2d');
		if (!ctx) return onerror('camera_unavailable');
		// Mirror like the preview, so the photo looks the way the person saw it.
		ctx.translate(canvas.width, 0);
		ctx.scale(-1, 1);
		ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
		canvas.toBlob((blob) => (blob ? onphoto(blob, URL.createObjectURL(blob)) : onerror('camera_unavailable')), 'image/jpeg', 0.8);
	}
</script>

<div class="camera">
	<!-- svelte-ignore a11y_media_has_caption -->
	<video bind:this={video} playsinline muted></video>
	<span class="guide" aria-hidden="true"></span>
	<button type="button" class="shutter" disabled={!ready} onclick={capture} aria-label={t('clock.take_photo')}>
		<Icon name="camera" size={22} />
	</button>
</div>

<style>
	.camera {
		position: relative;
		aspect-ratio: 3 / 4;
		width: 100%;
		border-radius: var(--radius-card);
		overflow: hidden;
		background: var(--bg-inverse);
	}
	video {
		width: 100%;
		height: 100%;
		object-fit: cover;
		transform: scaleX(-1);
	}
	.guide {
		position: absolute;
		left: 50%;
		top: 44%;
		width: 58%;
		aspect-ratio: 3 / 4;
		transform: translate(-50%, -50%);
		border: 2px dashed var(--icon-inverse);
		border-radius: 50%;
		opacity: 0.8;
	}
	.shutter {
		position: absolute;
		left: 50%;
		bottom: 16px;
		transform: translateX(-50%);
		width: 64px;
		height: 64px;
		border-radius: 50%;
		border: 4px solid var(--icon-inverse);
		background: var(--action-primary-bg);
		color: var(--action-primary-text);
		display: grid;
		place-items: center;
		cursor: pointer;
	}
	.shutter:disabled {
		opacity: 0.5;
	}
</style>
