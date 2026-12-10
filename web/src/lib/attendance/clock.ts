/**
 * Pure helpers for clocking in: the server clock (attendance time is always
 * server time, never the phone clock), distances and position flags.
 */
import { app, isApp } from '#lib/app/native.svelte.js';
import type { Locale } from '#lib/i18n/index.svelte.js';

/**
 * Milliseconds to add to the device clock to get server time. The server
 * stamped `serverIso` somewhere between sending the request and receiving the
 * answer, so the midpoint is the best guess.
 */
export function clockOffset(serverIso: string, sentAt: number, receivedAt: number): number {
	const server = Date.parse(serverIso);
	if (Number.isNaN(server)) return 0;
	return server - (sentAt + receivedAt) / 2;
}

/** Current server time given an offset from `clockOffset`. */
export function serverNow(offset: number, deviceNow: number = Date.now()): Date {
	return new Date(deviceNow + offset);
}

/** Great-circle distance in metres (same formula as the server). */
export function distanceM(lat1: number, lng1: number, lat2: number, lng2: number): number {
	const r = 6_371_000;
	const rad = (d: number) => (d * Math.PI) / 180;
	const dp = rad(lat2 - lat1);
	const dl = rad(lng2 - lng1);
	const a = Math.sin(dp / 2) ** 2 + Math.cos(rad(lat1)) * Math.cos(rad(lat2)) * Math.sin(dl / 2) ** 2;
	return 2 * r * Math.asin(Math.sqrt(a));
}

/** `24 m`, `340 m`, `1,2 km` (ID) / `1.2 km` (EN). */
export function formatMeters(m: number | null | undefined, locale: Locale): string {
	if (m === null || m === undefined || !Number.isFinite(m)) return '–';
	if (m < 1000) return `${Math.round(m)} m`;
	const km = new Intl.NumberFormat(locale === 'id' ? 'id-ID' : 'en-US', { maximumFractionDigits: 1 }).format(m / 1000);
	return `${km} km`;
}

export type Fix = { lat: number; lng: number; accuracy: number };
export type Place = { lat: number | null; lng: number | null; radius_m: number };

/** Distance to the work location and whether it is inside the radius; null when either point is unknown. */
export function placeCheck(fix: Fix | null, place: Place | null): { distance: number; inside: boolean } | null {
	if (!fix || !place || place.lat === null || place.lng === null) return null;
	const distance = Math.round(distanceM(fix.lat, fix.lng, place.lat, place.lng));
	return { distance, inside: distance <= place.radius_m };
}

/** `"outside,mock"` -> `['outside', 'mock']`. */
export function flagList(flags: string | null | undefined): string[] {
	return (flags ?? '')
		.split(',')
		.map((f) => f.trim())
		.filter(Boolean);
}

/** How a clock-in/out position is shown: inside, off-site, no location, or no punch at all. */
export type PlaceState = 'ok' | 'outside' | 'none' | 'empty';
export function placeState(at: string | null, flags: string, lat: number | null): PlaceState {
	if (!at) return 'empty';
	const list = flagList(flags);
	if (list.includes('no_location') || lat === null) return 'none';
	if (list.includes('outside')) return 'outside';
	return 'ok';
}

/** Minutes after midnight of a timestamp in a time zone. */
export function tsMinutes(ts: string, timeZone: string): number {
	const parts = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23', timeZone }).formatToParts(
		new Date(ts)
	);
	const get = (k: string) => Number(parts.find((p) => p.type === k)?.value ?? 0);
	return get('hour') * 60 + get('minute');
}

/** Mock-location flag of the last position: only the Android app can tell (Haily plugin). */
let lastMock = false;
export function getMockFlag(): boolean {
	return lastMock;
}

export type PositionResult = { ok: true; fix: Fix } | { ok: false; code: 'location_denied' | 'location_unavailable' };

/** One high-accuracy position, asked only when the employee clocks in. */
export function getPosition(timeout = 15000): Promise<PositionResult> {
	if (isApp()) {
		return app
			.position(timeout)
			.then((p): PositionResult => {
				lastMock = p.mock;
				return { ok: true, fix: { lat: p.lat, lng: p.lng, accuracy: Math.round(p.accuracy) } };
			})
			.catch((e: { code?: string }) => ({ ok: false, code: e?.code === 'location_denied' ? 'location_denied' : 'location_unavailable' }));
	}
	return new Promise((resolve) => {
		if (typeof navigator === 'undefined' || !navigator.geolocation) return resolve({ ok: false, code: 'location_unavailable' });
		navigator.geolocation.getCurrentPosition(
			(p) => resolve({ ok: true, fix: { lat: p.coords.latitude, lng: p.coords.longitude, accuracy: Math.round(p.coords.accuracy) } }),
			(e) => resolve({ ok: false, code: e.code === e.PERMISSION_DENIED ? 'location_denied' : 'location_unavailable' }),
			{ enableHighAccuracy: true, timeout, maximumAge: 0 }
		);
	});
}
