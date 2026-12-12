/**
 * Date and time helpers shared by screens. The API sends dates as `YYYY-MM-DD`,
 * times of day as minutes after midnight and timestamps as RFC 3339 UTC.
 */
import { i18n, t, type Locale } from '#lib/i18n/index.svelte.js';

const DATE_LOCALE: Record<Locale, string> = { id: 'id-ID', en: 'en-GB' };

/** `2026-12-10` -> a Date at noon UTC, so the calendar day is the same in every time zone. */
export function parseDate(iso: string): Date {
	return new Date(`${iso.slice(0, 10)}T12:00:00Z`);
}

/** `YYYY-MM-DD` of a moment in a time zone. */
export function isoDate(date: Date, timeZone: string): string {
	return new Intl.DateTimeFormat('en-CA', { timeZone, year: 'numeric', month: '2-digit', day: '2-digit' }).format(date);
}

export function addDays(iso: string, days: number): string {
	const d = parseDate(iso);
	d.setUTCDate(d.getUTCDate() + days);
	return d.toISOString().slice(0, 10);
}

/** Monday of the week that contains `iso`. */
export function weekStart(iso: string): string {
	const dow = (parseDate(iso).getUTCDay() + 6) % 7;
	return addDays(iso, -dow);
}

/** `10 Des 2026` / `10 Dec 2026`; `year: false` gives `10 Des`; `weekday` adds `Rab,`; `long` gives `10 Desember 2026`. */
export function formatDate(iso: string | null | undefined, opts: { year?: boolean; weekday?: boolean | 'long'; long?: boolean } = {}): string {
	if (!iso) return '–';
	return new Intl.DateTimeFormat(DATE_LOCALE[i18n.locale], {
		day: 'numeric',
		month: opts.long ? 'long' : 'short',
		year: opts.year === false ? undefined : 'numeric',
		weekday: opts.weekday === 'long' ? 'long' : opts.weekday ? 'short' : undefined,
		timeZone: 'UTC'
	})
		.format(parseDate(iso))
		.replace(/\./g, '');
}

/** `Desember 2026` / `December 2026` from a year and month (1–12) or `YYYY-MM`. */
export function formatMonth(year: number | string, month?: number): string {
	const [y, m] = typeof year === 'string' ? year.split('-').map(Number) : [year, month ?? 1];
	return new Intl.DateTimeFormat(DATE_LOCALE[i18n.locale], { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(
		new Date(Date.UTC(y, m - 1, 15))
	);
}

/** Date range: `22–24 Des 2026`, or a single date when both are equal. */
export function formatRange(start: string, end: string): string {
	if (start === end) return formatDate(start);
	if (start.slice(0, 7) === end.slice(0, 7)) return `${Number(start.slice(8, 10))}–${formatDate(end)}`;
	return `${formatDate(start, { year: start.slice(0, 4) !== end.slice(0, 4) })} – ${formatDate(end)}`;
}

/** Minutes after midnight -> `08.00` (ID) / `08:00` (EN). Values past 24h wrap. */
export function formatHM(minutes: number | null | undefined, locale: Locale = i18n.locale): string {
	if (minutes === null || minutes === undefined) return '–';
	const m = ((minutes % 1440) + 1440) % 1440;
	const sep = locale === 'id' ? '.' : ':';
	return `${String(Math.floor(m / 60)).padStart(2, '0')}${sep}${String(m % 60).padStart(2, '0')}`;
}

/** `HH:MM` (from `<input type="time">`) -> minutes, or null. */
export function parseHM(value: string): number | null {
	const m = /^(\d{1,2})[:.](\d{2})$/.exec(value.trim());
	if (!m) return null;
	const h = Number(m[1]);
	const min = Number(m[2]);
	return h < 24 && min < 60 ? h * 60 + min : null;
}

/** Minutes -> `HH:MM` for `<input type="time">`. */
export function toTimeInput(minutes: number | null | undefined): string {
	if (minutes === null || minutes === undefined) return '';
	const m = ((minutes % 1440) + 1440) % 1440;
	return `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
}

/** Duration: `1 j 30 m` / `1 h 30 m`. */
export function formatDuration(minutes: number): string {
	const h = Math.floor(minutes / 60);
	const m = minutes % 60;
	if (h && m) return t('time.hours_minutes', { h, m });
	if (h) return t('time.hours', { h });
	return t('time.minutes', { m });
}

/** Clock time of an RFC 3339 timestamp in the business time zone. */
export function formatClock(ts: string | null | undefined, timeZone: string): string {
	if (!ts) return '–';
	const d = new Date(ts);
	const parts = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23', timeZone }).formatToParts(d);
	const get = (k: string) => parts.find((p) => p.type === k)?.value ?? '00';
	return `${get('hour')}${i18n.locale === 'id' ? '.' : ':'}${get('minute')}`;
}

/** Notification-style age: `16 mnt`, `2 jam`, `Kemarin`, `8 Des`. */
export function formatAge(ts: string, timeZone: string, now: Date = new Date()): string {
	const d = new Date(ts);
	const mins = Math.max(0, Math.round((now.getTime() - d.getTime()) / 60000));
	if (mins < 1) return t('time.just_now');
	if (mins < 60) return t('time.ago_minutes', { n: mins });
	const today = isoDate(now, timeZone);
	const day = isoDate(d, timeZone);
	if (day === today) return t('time.ago_hours', { n: Math.floor(mins / 60) });
	if (day === addDays(today, -1)) return t('time.yesterday');
	return formatDate(day, { year: day.slice(0, 4) !== today.slice(0, 4) });
}
