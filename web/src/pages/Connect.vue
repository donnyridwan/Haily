<!--
  First screen of the Android app: connect this phone to the business server by
  scanning the invite QR code, pasting the invite link, or typing the address.
-->
<template>
	<AuthLayout :title="t('connect.title')" :lead="t('connect.lead')">
		<div class="flex w-full flex-col gap-3">
			<template v-if="scanning">
				<video ref="video" playsinline muted class="aspect-square w-full rounded-6 bg-surface-gray-10 object-cover"></video>
				<Button class="w-full" size="md" :label="t('common.cancel')" @click="stopScan" />
			</template>
			<template v-else>
				<Button v-if="Barcode" class="w-full" variant="solid" size="md" :label="t('connect.scan')" @click="scan">
					<template #prefix><Icon name="camera" /></template>
				</Button>
				<Button class="w-full" size="md" :label="t('connect.paste')" @click="paste">
					<template #prefix><Icon name="copy" /></template>
				</Button>
				<form class="flex flex-col gap-3" @submit.prevent="connect(address)">
					<TextInput v-model="address" size="md" :label="t('connect.address')" :description="t('connect.address_help')" inputmode="url" autocomplete="url" placeholder="hris.usahamu.id" required />
					<ErrorMessage v-if="error" :message="t(error)" />
					<Button class="w-full" variant="outline" size="md" type="submit" :loading="busy" :label="t('connect.connect')" />
				</form>
			</template>
		</div>
		<template #footer><Icon name="lock" :size="13" class="mt-0.5" />{{ t('connect.footer') }}</template>
	</AuthLayout>
</template>

<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, useTemplateRef } from 'vue';
import { useRouter } from 'vue-router';
import { Button, ErrorMessage, TextInput } from 'frappe-ui';
import { app, serverFromInput } from '#lib/app/native.js';
import AuthLayout from '#lib/auth/AuthLayout.vue';
import Icon from '#lib/components/Icon.vue';
import { t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';

type Detector = { detect(src: HTMLVideoElement): Promise<{ rawValue: string }[]> };
const Barcode = (globalThis as { BarcodeDetector?: new (o: { formats: string[] }) => Detector }).BarcodeDetector;

const router = useRouter();
const address = ref('');
const error = ref<string | null>(null);
const busy = ref(false);
const scanning = ref(false);
const video = useTemplateRef<HTMLVideoElement>('video');
let stream: MediaStream | null = null;
let timer: ReturnType<typeof setInterval> | undefined;

async function connect(input: string) {
	error.value = null;
	const target = serverFromInput(input);
	if (!target) return void (error.value = 'connect.bad_address');
	busy.value = true;
	try {
		const res = await fetch(`${target.server}/api/v1/public/info`, { credentials: 'omit' });
		if (!res.ok) throw new Error();
		await app.save(target.server, null);
		session.loaded = false;
		await session.load();
		await router.replace(target.invite ?? '/login');
	} catch {
		error.value = 'connect.unreachable';
	} finally {
		busy.value = false;
	}
}

async function paste() {
	try {
		address.value = (await navigator.clipboard.readText()).trim();
		if (address.value) connect(address.value);
	} catch {
		error.value = 'connect.paste_failed';
	}
}

async function scan() {
	if (!Barcode) return;
	error.value = null;
	try {
		stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' }, audio: false });
		scanning.value = true;
		await nextTick();
		const el = video.value;
		if (!el) return;
		el.srcObject = stream;
		await el.play();
		const detector = new Barcode({ formats: ['qr_code'] });
		timer = setInterval(async () => {
			if (!video.value) return;
			const codes = await detector.detect(video.value).catch(() => []);
			if (codes[0]?.rawValue) {
				stopScan();
				address.value = codes[0].rawValue;
				connect(address.value);
			}
		}, 400);
	} catch {
		stopScan();
		error.value = 'connect.camera_failed';
	}
}

function stopScan() {
	clearInterval(timer);
	stream?.getTracks().forEach((tr) => tr.stop());
	stream = null;
	scanning.value = false;
}
onBeforeUnmount(stopScan);
</script>
