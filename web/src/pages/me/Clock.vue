<!--
  Clock in/out: permission explainer (first time) → live front camera + GPS →
  POST /me/clock → recorded (09.09) or recorded with a flag (09.10).
  The time on screen and on the record is always the server's.
-->
<template>
	<PageHeader v-if="step !== 'done'" :title="title" back="/me" :close="step === 'camera'" :bell="false" />

	<!-- Phone: the steps fill the screen (buttons at the bottom). Laptop: a narrow centred column. -->
	<div class="mx-auto flex min-h-full w-full max-w-md flex-col md:min-h-0 md:py-4">
		<div v-if="loadError" class="flex flex-col gap-4 p-4">
			<Alert theme="red" :description="tError(loadError)" />
			<Button variant="solid" size="lg" class="w-full" :label="t('common.retry')" @click="load" />
		</div>
		<p v-else-if="step === 'loading' || !today" class="p-4 text-p-sm text-ink-gray-5" aria-busy="true">{{ t('common.loading') }}</p>
		<ClockExplain v-else-if="step === 'explain'" :business="business" :retention="retention" @continue="start" />
		<ClockDenied v-else-if="step === 'denied'" :code="cameraCode" :business="business" :can-skip="!today.rules.require_selfie" @retry="retryCamera" @skip="send" />
		<div v-else-if="step === 'camera'" class="flex flex-1 flex-col gap-3 p-4">
			<div class="relative">
				<Camera :key="cameraKey" @photo="onPhoto" @error="onCameraError" />
				<span class="absolute left-3 top-3 inline-flex items-center gap-1.5 rounded-4 bg-surface-base px-2 py-1 font-mono text-xs tabular-nums text-ink-gray-8">
					<Icon name="clock" :size="13" />{{ t('clock.camera.server_time', { time: formatTime(clock.now, today.timezone) }) }}
				</span>
				<span class="absolute bottom-[92px] left-1/2 -translate-x-1/2 whitespace-nowrap rounded-full bg-surface-gray-9 px-2.5 py-1 text-sm font-medium text-ink-gray-1">
					{{ t('clock.camera.hint') }}
				</span>
			</div>
			<div class="flex items-center gap-2.5 rounded-6 border border-outline-gray-2 bg-surface-base p-3" aria-live="polite">
				<span class="grid size-8 flex-none place-items-center rounded-4" :class="locTone">
					<Icon :name="position && !position.ok ? 'mapPinOff' : 'mapPin'" :size="16" />
				</span>
				<span class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="text-base font-medium text-ink-gray-8">{{ locText[0] }}</span>
					<span class="text-sm text-ink-gray-5">{{ locText[1] }}</span>
				</span>
				<Button v-if="position && !position.ok" variant="subtle" :label="t('common.retry')" @click="locate" />
			</div>
		</div>
		<div v-else-if="step === 'sending' || step === 'failed'" class="flex flex-1 flex-col items-center gap-3 p-4 text-center" :aria-busy="step === 'sending'">
			<img v-if="photoUrl" class="mt-6 h-[200px] w-40 rounded-6 object-cover" :src="photoUrl" :alt="t('clock.result.photo_alt')" />
			<p v-if="step === 'sending'" class="text-base font-medium text-ink-gray-8">{{ t('clock.sending') }}</p>
			<template v-else>
				<h2 class="text-3xl font-medium text-ink-gray-9">{{ t('clock.failed') }}</h2>
				<p class="text-p-base text-ink-gray-5" role="alert">{{ tError(sendError) }}</p>
				<span class="flex-1 md:hidden"></span>
				<Button v-if="finished" variant="solid" size="lg" class="w-full" route="/me" :label="t('clock.result.back_home')" />
				<template v-else>
					<Button variant="solid" size="lg" class="w-full" :label="t('clock.send_again')" @click="send">
						<template #prefix><Icon name="refresh" /></template>
					</Button>
					<Button variant="subtle" size="lg" class="w-full" :label="t('clock.retake')" @click="retake">
						<template #prefix><Icon name="camera" /></template>
					</Button>
				</template>
			</template>
		</div>
		<ClockResult v-else-if="step === 'done' && result" :result="result" :today="today" :action="action" :photo-url="photoUrl" :name="(session.user?.name ?? '').split(' ')[0]" />
	</div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import { useRouter } from 'vue-router';
import { Alert, Button } from 'frappe-ui';
import { ApiError, get, upload } from '#lib/api/client.js';
import ClockDenied from '#lib/attendance/ClockDenied.vue';
import ClockExplain from '#lib/attendance/ClockExplain.vue';
import ClockResult from '#lib/attendance/ClockResult.vue';
import { formatMeters, getMockFlag, getPosition, placeCheck, type PositionResult } from '#lib/attendance/clock.js';
import { ServerClock } from '#lib/attendance/server-clock.js';
import type { ClockResult as Result, Today } from '#lib/attendance/types.js';
import { Camera, Icon } from '#lib/components/index.js';
import { formatTime, i18n, t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const READY_KEY = 'haily.clock.ready';
type Step = 'loading' | 'explain' | 'camera' | 'denied' | 'sending' | 'failed' | 'done';

const router = useRouter();
const clock = reactive(new ServerClock());
const step = ref<Step>('loading');
const today = ref<Today | null>(null);
const loadError = ref<string | null>(null);
const cameraCode = ref('camera_denied');
const cameraKey = ref(0);
const position = ref<PositionResult | null>(null);
let positionTask: Promise<PositionResult> | null = null;
const photo = ref<Blob | null>(null);
const photoUrl = ref<string | null>(null);
const sendError = ref<string | null>(null);
const result = ref<Result | null>(null);

const action = computed<'in' | 'out'>(() => (today.value?.next_action === 'out' ? 'out' : 'in'));
const title = computed(() => t(action.value === 'out' ? 'clock.title_out' : 'clock.title_in'));
const business = computed(() => session.info?.business.name ?? '');
const retention = computed(() => today.value?.rules.photo_retention_days ?? 90);
const check = computed(() => (position.value?.ok && today.value ? placeCheck(position.value.fix, today.value.location) : null));
const finished = computed(() => sendError.value === 'attendance.already_clocked_in' || sendError.value === 'attendance.already_clocked_out');

const locTone = computed(() => {
	const p = position.value;
	if (!p) return 'bg-surface-gray-2 text-ink-gray-7';
	if (!p.ok) return 'bg-surface-red-2 text-ink-red-7';
	return check.value && !check.value.inside ? 'bg-surface-amber-2 text-ink-amber-7' : 'bg-surface-green-2 text-ink-green-7';
});
const locText = computed<[string, string]>(() => {
	const p = position.value;
	if (!p) return [t('clock.loc.locating'), t('clock.loc.locating_sub')];
	if (!p.ok) return [t(p.code === 'location_denied' ? 'clock.loc.denied' : 'clock.loc.unavailable'), t('clock.loc.none_text')];
	const accuracy = formatMeters(p.fix.accuracy, i18n.locale);
	const c = check.value;
	if (!c) return [t('clock.loc.found'), t('clock.loc.accuracy', { accuracy })];
	return [
		t(c.inside ? 'clock.loc.inside' : 'clock.loc.outside', { place: today.value?.location.name ?? '' }),
		t('clock.loc.detail', { distance: formatMeters(c.distance, i18n.locale), accuracy })
	];
});

async function load() {
	loadError.value = null;
	try {
		const sent = Date.now();
		const data = await get<Today>('/me/today');
		clock.sync(data.server_time, sent);
		today.value = data;
		if (data.next_action === 'done') return router.replace('/me');
		step.value = localStorage.getItem(READY_KEY) === '1' ? 'camera' : 'explain';
		if (step.value === 'camera') locate();
	} catch (e) {
		loadError.value = e instanceof ApiError ? e.code : 'unknown';
	}
}

/** Location is asked only now, when the employee is clocking in. */
function locate() {
	position.value = null;
	positionTask = getPosition().then((p) => (position.value = p));
}

function start() {
	localStorage.setItem(READY_KEY, '1');
	step.value = 'camera';
	locate();
}

function onCameraError(code: string) {
	cameraCode.value = code;
	step.value = 'denied';
}

function retryCamera() {
	cameraKey.value++;
	step.value = 'camera';
	if (!position.value?.ok) locate();
}

function onPhoto(blob: Blob, url: string) {
	if (photoUrl.value) URL.revokeObjectURL(photoUrl.value);
	photo.value = blob;
	photoUrl.value = url;
	send();
}

async function send() {
	step.value = 'sending';
	sendError.value = null;
	const pos = position.value ?? (await (positionTask ?? getPosition()));
	try {
		result.value = await upload<Result>('/me/clock', {
			action: action.value,
			lat: pos.ok ? pos.fix.lat : null,
			lng: pos.ok ? pos.fix.lng : null,
			accuracy: pos.ok ? pos.fix.accuracy : null,
			mock: getMockFlag(),
			file: photo.value
		});
		step.value = 'done';
	} catch (e) {
		sendError.value = e instanceof ApiError ? e.code : 'unknown';
		step.value = 'failed';
	}
}

function retake() {
	photo.value = null;
	cameraKey.value++;
	step.value = 'camera';
}

let stop = () => {};
onMounted(() => {
	load();
	stop = clock.start();
});
onBeforeUnmount(() => {
	stop();
	if (photoUrl.value) URL.revokeObjectURL(photoUrl.value);
});
</script>
