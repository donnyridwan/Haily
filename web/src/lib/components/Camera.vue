<!--
  Live front camera only (no gallery). The photo is downscaled to about 720 px
  on the longest side and sent as JPEG; the server re-encodes it and drops EXIF.
-->
<template>
	<div class="relative aspect-[3/4] w-full overflow-hidden rounded-lg bg-surface-gray-9">
		<video ref="video" class="h-full w-full -scale-x-100 object-cover" playsinline muted></video>
		<span class="pointer-events-none absolute left-1/2 top-[44%] aspect-[3/4] w-[58%] -translate-x-1/2 -translate-y-1/2 rounded-[50%] border-2 border-dashed border-outline-gray-1 opacity-80" aria-hidden="true"></span>
		<button
			type="button"
			class="absolute bottom-4 left-1/2 grid size-16 -translate-x-1/2 place-items-center rounded-full border-4 border-outline-gray-1 bg-surface-gray-7 text-ink-gray-1 disabled:opacity-50"
			:disabled="!ready"
			:aria-label="t('clock.take_photo')"
			@click="capture"
		>
			<Icon name="camera" :size="22" />
		</button>
	</div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import { t } from '#lib/i18n/index.js';
import Icon from './Icon.vue';

const emit = defineEmits<{ photo: [blob: Blob, url: string]; error: [code: string] }>();
const video = useTemplateRef<HTMLVideoElement>('video');
const ready = ref(false);
let stream: MediaStream | null = null;

onMounted(async () => {
	if (!navigator.mediaDevices?.getUserMedia) return emit('error', window.isSecureContext ? 'camera_unavailable' : 'camera_https');
	try {
		stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'user', width: { ideal: 960 } }, audio: false });
		if (!video.value) return;
		video.value.srcObject = stream;
		await video.value.play();
		ready.value = true;
	} catch (e) {
		emit('error', (e as DOMException)?.name === 'NotAllowedError' ? 'camera_denied' : 'camera_unavailable');
	}
});
onBeforeUnmount(() => stream?.getTracks().forEach((tr) => tr.stop()));

function capture() {
	const v = video.value;
	if (!v) return;
	const max = 720;
	const scale = Math.min(1, max / Math.max(v.videoWidth, v.videoHeight));
	const canvas = document.createElement('canvas');
	canvas.width = Math.round(v.videoWidth * scale);
	canvas.height = Math.round(v.videoHeight * scale);
	const ctx = canvas.getContext('2d');
	if (!ctx) return emit('error', 'camera_unavailable');
	// Mirror like the preview, so the photo looks the way the person saw it.
	ctx.translate(canvas.width, 0);
	ctx.scale(-1, 1);
	ctx.drawImage(v, 0, 0, canvas.width, canvas.height);
	canvas.toBlob((blob) => (blob ? emit('photo', blob, URL.createObjectURL(blob)) : emit('error', 'camera_unavailable')), 'image/jpeg', 0.8);
}
</script>
