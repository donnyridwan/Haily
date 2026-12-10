/** Pure numbers for the admin home: on-time rate, per-location counts, flagged people. */
import type { DailyRow } from './types.js';

/** Statuses of people expected at work that day (leave, sick, day off and future days don't count). */
const EXPECTED = new Set(['present', 'late', 'absent', 'alfa', 'not_yet']);

export function onTime(rows: readonly DailyRow[]): { onTime: number; expected: number } {
	let on = 0;
	let expected = 0;
	for (const r of rows) {
		if (!EXPECTED.has(r.status)) continue;
		expected += 1;
		if (r.status === 'present') on += 1;
	}
	return { onTime: on, expected };
}

/** Whole percent, or null when there is nothing to divide by. */
export function percent(part: number, whole: number): number | null {
	return whole > 0 ? Math.round((part * 100) / whole) : null;
}

const clockedIn = (r: DailyRow) => !!r.record?.in_at;

/** Clocked in / expected per location, in first-seen order. */
export function byLocation(rows: readonly DailyRow[]): { id: number; name: string; clockedIn: number; total: number }[] {
	const map = new Map<number, { id: number; name: string; clockedIn: number; total: number }>();
	for (const r of rows) {
		const expected = EXPECTED.has(r.status) || clockedIn(r);
		if (!expected) continue;
		const loc = map.get(r.location_id) ?? { id: r.location_id, name: r.location_name, clockedIn: 0, total: 0 };
		loc.total += 1;
		if (clockedIn(r)) loc.clockedIn += 1;
		map.set(r.location_id, loc);
	}
	return [...map.values()];
}

/** People with a flagged clock-in/out today and their distinct flags (`outside`, `no_location`, ...). */
export function flagged(rows: readonly DailyRow[]): { name: string; flags: string[] }[] {
	return rows
		.filter((r) => r.flagged && r.record)
		.map((r) => ({
			name: r.name,
			flags: [...new Set(`${r.record!.in_flags},${r.record!.out_flags}`.split(',').filter(Boolean))]
		}));
}

/** Earliest scheduled start (minutes) among people not in yet, with its shift name. */
export function earliestStart(rows: readonly DailyRow[]): { min: number; shift: string | null } | null {
	let best: { min: number; shift: string | null } | null = null;
	for (const r of rows) {
		const s = r.plan.schedule;
		if (r.status !== 'not_yet' || !s) continue;
		if (!best || s.start_min < best.min) best = { min: s.start_min, shift: r.plan.shift_name };
	}
	return best;
}

/** Whole days from `from` to `to` (both `YYYY-MM-DD`). */
export function daysBetween(from: string, to: string): number {
	return Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000);
}
