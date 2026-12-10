/** Daily recap: tile filters and grouping (needs attention first). */
import type { DailyRow } from './types.js';
import { flagList } from './clock.js';

export type TileFilter = 'clocked_in' | 'late' | 'not_in' | 'missing_out' | 'flagged';

export type Filters = { tile: TileFilter | null; status: string; shift: string; corrected: boolean };

export function isFlagged(r: DailyRow): boolean {
	return r.flagged;
}

/** Shift label key of a row: shift id, `default` or `off` (for the shift filter). */
export function shiftKey(r: DailyRow): string {
	return r.plan.kind === 'shift' && r.plan.shift_id !== null ? String(r.plan.shift_id) : r.plan.kind;
}

export function matches(r: DailyRow, f: Filters): boolean {
	switch (f.tile) {
		case 'clocked_in':
			if (!r.record?.in_at) return false;
			break;
		case 'late':
			if (r.status !== 'late') return false;
			break;
		case 'not_in':
			if (r.status !== 'absent' && r.status !== 'not_yet') return false;
			break;
		case 'missing_out':
			if (!r.previous) return false;
			break;
		case 'flagged':
			if (!r.flagged) return false;
			break;
	}
	if (f.status && r.status !== f.status) return false;
	if (f.shift && shiftKey(r) !== f.shift) return false;
	if (f.corrected && !(r.record?.corrected || r.previous?.record.corrected)) return false;
	return true;
}

/** How much a row needs attention: lower comes first. */
function weight(r: DailyRow): number {
	if (r.status === 'absent' || r.status === 'not_yet' || r.status === 'alfa') return 0;
	if (r.status === 'late') return 1;
	if (r.flagged) return 2;
	if (r.previous || r.missing_out) return 3;
	return 4;
}

/** Split into needs attention / clocked in / the rest (off, leave). */
export function groupRows(rows: DailyRow[], f: Filters) {
	const list = rows.filter((r) => matches(r, f));
	const attention = list.filter((r) => r.attention).sort((a, b) => weight(a) - weight(b) || a.name.localeCompare(b.name));
	const clockedIn = list.filter((r) => !r.attention && r.record?.in_at);
	const other = list.filter((r) => !r.attention && !r.record?.in_at);
	return { attention, clockedIn, other };
}

/** The flags of today's clock-in and clock-out together, without repeats. */
export function rowFlags(r: { in_flags: string; out_flags: string } | null | undefined): string[] {
	if (!r) return [];
	return [...new Set([...flagList(r.in_flags), ...flagList(r.out_flags)])];
}
