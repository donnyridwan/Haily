<!--
  Clock-in location: name, address, point (typed, pasted from a maps link, or
  the device's current position), radius, and a map preview of the radius.
  Used by setup step 3 (variant "wizard", slider) and the settings dialog.
-->
<template>
	<div class="flex flex-col gap-4">
		<div :class="variant === 'wizard' ? 'grid gap-4 md:grid-cols-2' : 'flex flex-col gap-4'">
			<TextInput v-model="value.name" :label="t('settings.location.name')" required maxlength="80" :aria-invalid="!!fieldError('name') || undefined" :error="fieldError('name') ?? undefined" />
			<TextInput v-model="value.address" :label="t('settings.location.address')" maxlength="300" autocomplete="street-address" />
		</div>

		<MapView v-if="hasPoint" :lat="value.lat!" :lng="value.lng!" :radius="value.radius_m" :height="mapHeight" :zoom="zoom" />
		<div v-else class="flex flex-col items-center justify-center gap-2 rounded border border-dashed border-outline-gray-3 bg-surface-gray-1 text-ink-gray-5" :style="{ height: `${mapHeight}px` }">
			<Icon name="mapPin" :size="20" />
			<span class="text-p-sm">{{ t('settings.location.no_point') }}</span>
		</div>

		<div class="grid items-end gap-3 md:grid-cols-[1fr_1fr_auto]">
			<TextInput v-model="latText" class="font-mono" :label="t('settings.location.lat')" inputmode="decimal" placeholder="-6.2383" :aria-invalid="!!fieldError('lat') || undefined" @update:model-value="typed('lat', String($event))" @paste="pasteIntoLat" />
			<TextInput v-model="lngText" class="font-mono" :label="t('settings.location.lng')" inputmode="decimal" placeholder="106.9756" :aria-invalid="!!fieldError('lng') || undefined" @update:model-value="typed('lng', String($event))" />
			<Button :disabled="locating" :label="locating ? t('settings.location.locating') : t('settings.location.use_current')" @click="useCurrent">
				<template #prefix><Icon name="mapPin" /></template>
			</Button>
		</div>
		<ErrorMessage v-if="geoError" :message="tError(geoError)" />
		<ErrorMessage v-if="fieldError('lat') || fieldError('lng')" :message="fieldError('lat') ?? fieldError('lng') ?? ''" />

		<div class="flex flex-col gap-1.5">
			<TextInput v-model="link" :label="t('settings.location.paste_link')" placeholder="https://maps.google.com/…" inputmode="url">
				<template #prefix><Icon name="link" :size="14" /></template>
			</TextInput>
			<ErrorMessage v-if="link.trim() && !linkPoint" :message="t('settings.location.link_not_found')" />
			<p v-else class="text-p-sm text-ink-gray-5">{{ t('settings.location.paste_link_hint') }}</p>
		</div>

		<div v-if="variant === 'wizard'" class="flex flex-col gap-1.5">
			<div class="flex items-center justify-between">
				<label class="text-xs text-ink-gray-5" :for="`${id}-radius`">{{ t('settings.location.radius') }}</label>
				<span class="font-mono text-base text-ink-gray-8">{{ value.radius_m }} m</span>
			</div>
			<input :id="`${id}-radius`" v-model.number="value.radius_m" class="w-full accent-current text-ink-gray-8" type="range" min="10" max="500" step="10" />
			<p class="text-p-sm text-ink-gray-5">{{ t('settings.location.radius_hint') }}</p>
		</div>
		<div v-else class="flex flex-col gap-1.5">
			<label class="text-xs text-ink-gray-5" :for="`${id}-radius`">{{ t('settings.location.radius') }}</label>
			<NumberUnit :id="`${id}-radius`" v-model="value.radius_m" :unit="t('settings.location.meters')" :min="10" :max="10000" :width="240" :invalid="!!fieldError('radius_m')" />
			<ErrorMessage v-if="fieldError('radius_m')" :message="fieldError('radius_m') ?? ''" />
			<p v-else class="text-p-sm text-ink-gray-5">{{ t('settings.location.radius_hint') }}</p>
		</div>
	</div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Button, ErrorMessage, TextInput } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import MapView from '#lib/components/MapView.vue';
import { t, tError } from '#lib/i18n/index.js';
import { parseCoords, roundCoord, zoomFor } from './logic.js';
import NumberUnit from './NumberUnit.vue';
import type { LocationInput } from './types.js';

const value = defineModel<LocationInput>({ required: true });
const props = withDefaults(
	defineProps<{
		variant?: 'wizard' | 'dialog';
		/** Server error: `{ code, field }`. */
		error?: { code: string; field?: string } | null;
		id?: string;
	}>(),
	{ variant: 'dialog', error: null, id: 'loc' }
);

const latText = ref((value.value.lat ?? '').toString());
const lngText = ref((value.value.lng ?? '').toString());
const link = ref('');
const locating = ref(false);
const geoError = ref<string | null>(null);

const hasPoint = computed(() => value.value.lat !== null && value.value.lng !== null);
const mapHeight = computed(() => (props.variant === 'wizard' ? 190 : 220));
/** Largest zoom at which the radius circle still fits the map. */
const zoom = computed(() => zoomFor(Number(value.value.radius_m) || 100, value.value.lat ?? 0, mapHeight.value));
const fieldError = (f: string) => (props.error?.field === f ? tError(props.error.code) : null);

function setPoint(lat: number, lng: number) {
	value.value.lat = roundCoord(lat);
	value.value.lng = roundCoord(lng);
	latText.value = String(value.value.lat);
	lngText.value = String(value.value.lng);
}
function typed(which: 'lat' | 'lng', text: string) {
	const n = Number(text.replace(',', '.'));
	value.value[which] = text.trim() === '' || !Number.isFinite(n) ? null : n;
}
function pasteIntoLat(e: ClipboardEvent) {
	const p = parseCoords(e.clipboardData?.getData('text') ?? '');
	if (p) {
		e.preventDefault();
		setPoint(p.lat, p.lng);
	}
}
const linkPoint = computed(() => (link.value.trim() ? parseCoords(link.value) : null));
watch(linkPoint, (p) => p && setPoint(p.lat, p.lng));

function useCurrent() {
	geoError.value = null;
	if (!('geolocation' in navigator)) {
		geoError.value = 'location_unavailable';
		return;
	}
	locating.value = true;
	navigator.geolocation.getCurrentPosition(
		(pos) => {
			locating.value = false;
			setPoint(pos.coords.latitude, pos.coords.longitude);
		},
		(err) => {
			locating.value = false;
			geoError.value = err.code === err.PERMISSION_DENIED ? 'location_denied' : 'location_unavailable';
		},
		{ enableHighAccuracy: true, timeout: 15000, maximumAge: 0 }
	);
}
</script>
