/** Week grid and month navigation helpers for the schedule and history screens. */
import { addDays, formatHM } from '#lib/format.js';
import { t, type Locale } from '#lib/i18n/index.js';
import type { Plan, Schedule } from './types.js';

/** The 7 dates of the week that starts on `start` (a Monday). */
export function weekDates(start: string): string[] {
	return Array.from({ length: 7 }, (_, i) => addDays(start, i));
}

/** ISO weekday 1 (Monday) … 7 (Sunday) of a date. */
export function weekday(iso: string): number {
	const d = new Date(`${iso.slice(0, 10)}T12:00:00Z`).getUTCDay();
	return d === 0 ? 7 : d;
}

/** `YYYY-MM` shifted by `delta` months. */
export function shiftMonth(month: string, delta: number): string {
	const [y, m] = month.split('-').map(Number);
	const total = y * 12 + (m - 1) + delta;
	return `${Math.floor(total / 12)}-${String((total % 12) + 1).padStart(2, '0')}`;
}

/** Days of `YYYY-MM`. */
export function daysInMonth(month: string): number {
	const [y, m] = month.split('-').map(Number);
	return new Date(Date.UTC(y, m, 0)).getUTCDate();
}

/** A shift that ends at or before it starts crosses midnight. */
export function isOvernight(start: number, end: number): boolean {
	return end <= start;
}

/** `08.00–17.00` (ID) / `08:00–17:00` (EN). */
export function hours(s: Schedule | null | undefined, locale?: Locale, sep = '–'): string {
	if (!s) return '';
	return `${formatHM(s.start_min, locale)}${sep}${formatHM(s.end_min, locale)}`;
}

/** Name of a planned day (a holiday shows its own name); `withHours` adds the shift hours. */
export function planLabel(p: Plan, withHours = false): string {
	if (p.kind === 'off' || p.kind === 'holiday') return p.holiday ?? t('attendance.shift.off');
	const name = p.kind === 'shift' ? (p.shift_name ?? '') : t('attendance.shift.default');
	return withHours ? `${name} ${hours(p.schedule)}` : name;
}

/** Value of a schedule cell for `PUT /schedule`. */
export function cellValue(plan: Plan): 'default' | 'off' | number {
	if (plan.kind === 'shift' && plan.shift_id !== null) return plan.shift_id;
	// A holiday is not an assignment: the cell stays on the default plan.
	return plan.kind === 'off' ? 'off' : 'default';
}

/** Background class for a shift (decoration only: cells always show the name). */
const SWATCHES = ['bg-surface-violet-2', 'bg-surface-blue-2', 'bg-surface-amber-2', 'bg-surface-green-2', 'bg-surface-red-2', 'bg-surface-cyan-2', 'bg-surface-purple-2'];
export function swatch(plan: Pick<Plan, 'kind' | 'shift_id'>, shiftIds: number[]): string {
	if (plan.kind === 'off' || plan.kind === 'holiday') return 'bg-surface-gray-2';
	if (plan.kind !== 'shift' || plan.shift_id === null) return 'bg-surface-gray-1';
	const i = shiftIds.indexOf(plan.shift_id);
	return SWATCHES[(i < 0 ? plan.shift_id : i) % SWATCHES.length];
}

/** `22–24 Des`, `30 Des – 2 Jan` or `10 Des` (no year), for short labels. */
export function shortRange(start: string, end: string, fmt: (iso: string) => string): string {
	if (start === end) return fmt(start);
	if (start.slice(0, 7) === end.slice(0, 7)) return `${Number(start.slice(8, 10))}–${fmt(end)}`;
	return `${fmt(start)} – ${fmt(end)}`;
}
