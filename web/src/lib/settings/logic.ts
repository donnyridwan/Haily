/** Pure helpers for the setup wizard and the settings screens. */

export const TIMEZONES = ['Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura'] as const;
export type Timezone = (typeof TIMEZONES)[number];

/** WIB / WITA / WIT for a business time zone. */
export function tzShort(tz: string): string {
	return tz === 'Asia/Makassar' ? 'WITA' : tz === 'Asia/Jayapura' ? 'WIT' : 'WIB';
}

/** i18n key of the long time zone label (`WIB · Jakarta (GMT+7)`). */
export function tzLabelKey(tz: string): string {
	return `settings.tz_${tzShort(tz).toLowerCase()}`;
}

/**
 * Coordinates from a pasted Google Maps / OpenStreetMap link or a plain
 * `lat, lng` pair. Returns null when nothing usable is found.
 */
export function parseCoords(text: string): { lat: number; lng: number } | null {
	const s = decodeURIComponent(text.trim());
	const num = String.raw`(-?\d{1,3}(?:\.\d+)?)`;
	const patterns = [
		new RegExp(String.raw`!3d${num}!4d${num}`), // place pin in /place/ links
		new RegExp(String.raw`@${num},\s*${num}`), // map center
		new RegExp(String.raw`[?&](?:q|query|ll|destination|center)=${num},\s*${num}`),
		new RegExp(String.raw`[?&]mlat=${num}&mlon=${num}`), // openstreetmap.org
		new RegExp(String.raw`^${num}\s*[,;\s]\s*${num}$`) // plain pair
	];
	for (const re of patterns) {
		const m = re.exec(s);
		if (!m) continue;
		const lat = Number(m[1]);
		const lng = Number(m[2]);
		if (Number.isFinite(lat) && Number.isFinite(lng) && Math.abs(lat) <= 90 && Math.abs(lng) <= 180) {
			return { lat, lng };
		}
	}
	return null;
}

/** Largest map zoom (10–18) at which a radius circle still fits `height` px of map. */
export function zoomFor(radiusM: number, lat: number, height: number): number {
	for (let z = 18; z > 10; z--) {
		const metersPerPx = (156543.03 * Math.cos((lat * Math.PI) / 180)) / 2 ** z;
		if (radiusM / metersPerPx <= height * 0.45) return z;
	}
	return 10;
}

/** Round a coordinate to 6 decimals (~10 cm). */
export function roundCoord(v: number): number {
	return Math.round(v * 1e6) / 1e6;
}

/**
 * Work days as a short summary: consecutive days become a range
 * (`Sen–Sab`), others are listed (`Sen, Rab, Jum`). Weekdays are 1 (Mon) – 7 (Sun).
 */
export function daysSummary(days: number[], label: (d: number) => string): string {
	const sorted = [...new Set(days)].filter((d) => d >= 1 && d <= 7).sort((a, b) => a - b);
	if (sorted.length === 0) return '';
	const runs: number[][] = [];
	for (const d of sorted) {
		const last = runs[runs.length - 1];
		if (last && d === last[last.length - 1] + 1) last.push(d);
		else runs.push([d]);
	}
	return runs
		.map((r) => (r.length >= 3 ? `${label(r[0])}–${label(r[r.length - 1])}` : r.map(label).join(', ')))
		.join(', ');
}

export type WorkDay = { weekday: number; is_workday: boolean; start_min: number; end_min: number };

/** The 7-day work week for "same hours on the selected days" (setup step 4). */
export function weekFrom(selected: number[], start: number, end: number, base: WorkDay[] = []): WorkDay[] {
	return [1, 2, 3, 4, 5, 6, 7].map((weekday) => {
		const on = selected.includes(weekday);
		const old = base.find((d) => d.weekday === weekday);
		return {
			weekday,
			is_workday: on,
			start_min: on ? start : (old?.start_min ?? start),
			end_min: on ? end : (old?.end_min ?? end)
		};
	});
}

/** Indonesian phone number as digits for wa.me links: `0812-1111` -> `628121111`. */
export function waNumber(phone: string): string {
	const digits = phone.replace(/\D/g, '');
	if (digits.startsWith('0')) return `62${digits.slice(1)}`;
	return digits;
}

/** WhatsApp share link; with a phone number it opens that chat. */
export function waLink(text: string, phone?: string | null): string {
	const n = phone ? waNumber(phone) : '';
	return `https://wa.me/${n}?text=${encodeURIComponent(text)}`;
}

/** Compare `v1.4.2` style versions: negative when a < b, 0 when equal, positive when a > b. */
export function compareVersions(a: string, b: string): number {
	const parts = (v: string) =>
		v
			.trim()
			.replace(/^v/i, '')
			.split(/[-+]/)[0]
			.split('.')
			.map((p) => Number.parseInt(p, 10) || 0);
	const pa = parts(a);
	const pb = parts(b);
	for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
		const d = (pa[i] ?? 0) - (pb[i] ?? 0);
		if (d !== 0) return d;
	}
	return 0;
}

/** File size: `48 MB`, `1,2 GB` (decimal separator per locale). */
export function formatBytes(bytes: number, locale: 'id' | 'en' = 'id'): string {
	const units = ['B', 'KB', 'MB', 'GB', 'TB'];
	let v = bytes;
	let i = 0;
	while (v >= 1024 && i < units.length - 1) {
		v /= 1024;
		i++;
	}
	const digits = i === 0 || v >= 10 ? 0 : 1;
	const n = new Intl.NumberFormat(locale === 'id' ? 'id-ID' : 'en-US', { maximumFractionDigits: digits }).format(v);
	return `${n} ${units[i]}`;
}

/** First letter upper case (activity labels are written as verb phrases). */
export function capitalize(s: string): string {
	return s ? s[0].toLocaleUpperCase() + s.slice(1) : s;
}

export type InviteRow = { name: string; phone: string; position: string };

/** Rows the admin filled in, and whether any row is only partly filled. */
export function filledRows(rows: InviteRow[]): { rows: InviteRow[]; partial: number[] } {
	const out: InviteRow[] = [];
	const partial: number[] = [];
	rows.forEach((r, i) => {
		const vals = [r.name, r.phone, r.position].map((v) => v.trim());
		const n = vals.filter(Boolean).length;
		if (n === 3) out.push({ name: vals[0], phone: vals[1], position: vals[2] });
		else if (n > 0) partial.push(i);
	});
	return { rows: out, partial };
}
