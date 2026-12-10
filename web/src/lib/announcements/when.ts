/** "When" labels for announcements: today / yesterday / a date, plus the clock time, in the business time zone. */
import { addDays, formatClock, formatDate, isoDate } from '#lib/format.js';
import { t } from '#lib/i18n/index.svelte.js';

export type When = { day: 'today' | 'yesterday' | 'date'; date: string; time: string };

export function when(ts: string, timeZone: string, now: Date = new Date()): When {
	const day = isoDate(new Date(ts), timeZone);
	const today = isoDate(now, timeZone);
	const time = formatClock(ts, timeZone);
	if (day === today) return { day: 'today', date: day, time };
	if (day === addDays(today, -1)) return { day: 'yesterday', date: day, time };
	return { day: 'date', date: formatDate(day, { year: day.slice(0, 4) !== today.slice(0, 4) }), time };
}

/** Admin list (07.1): `Hari ini, 07.40` · `Kemarin` · `2 Des`. */
export function listWhen(ts: string, timeZone: string, now?: Date): string {
	const w = when(ts, timeZone, now);
	if (w.day === 'today') return t('announcements.today_at', { time: w.time });
	if (w.day === 'yesterday') return t('announcements.yesterday');
	return w.date;
}

/** Detail meta (09.28): `hari ini 07.40` · `kemarin 07.40` · `2 Des 07.40`. */
export function detailWhen(ts: string, timeZone: string, now?: Date): string {
	const w = when(ts, timeZone, now);
	if (w.day === 'today') return t('announcements.today_lower', { time: w.time });
	if (w.day === 'yesterday') return t('announcements.yesterday_lower', { time: w.time });
	return t('announcements.date_at', { date: w.date, time: w.time });
}

/** First name of the author for compact lists. */
export const firstName = (name: string | null) => (name ?? '').trim().split(/\s+/)[0] || '–';
