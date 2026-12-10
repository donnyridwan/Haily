import { describe, expect, it } from 'vitest';
import { byLocation, daysBetween, earliestStart, flagged, onTime, percent } from './stats.js';
import type { DailyRow } from './types.js';

function row(p: Partial<DailyRow> & { status: string }): DailyRow {
	return {
		employee_id: 1,
		name: 'Rina Wulandari',
		location_id: 1,
		location_name: 'Toko Pusat',
		flagged: false,
		missing_out: false,
		attention: false,
		plan: { kind: 'default', shift_name: null, schedule: { start_min: 480, end_min: 1020 } },
		record: null,
		...p
	};
}
const inAt = { in_at: '2026-12-10T01:00:00Z', in_flags: '', out_flags: '' };

describe('home stats', () => {
	it('on-time rate counts only people expected at work', () => {
		const rows = [
			row({ status: 'present', record: inAt }),
			row({ status: 'late', record: inAt }),
			row({ status: 'not_yet' }),
			row({ status: 'leave' }),
			row({ status: 'off' }),
			row({ status: 'sick' })
		];
		expect(onTime(rows)).toEqual({ onTime: 1, expected: 3 });
		expect(percent(1, 3)).toBe(33);
		expect(percent(0, 0)).toBeNull();
	});

	it('groups clocked-in counts by location', () => {
		const rows = [
			row({ status: 'present', record: inAt }),
			row({ status: 'not_yet' }),
			row({ status: 'late', record: inAt, location_id: 2, location_name: 'Cabang Timur' }),
			row({ status: 'leave', location_id: 2, location_name: 'Cabang Timur' })
		];
		expect(byLocation(rows)).toEqual([
			{ id: 1, name: 'Toko Pusat', clockedIn: 1, total: 2 },
			{ id: 2, name: 'Cabang Timur', clockedIn: 1, total: 1 }
		]);
	});

	it('lists flagged people with distinct flags from in and out', () => {
		const rows = [
			row({ status: 'present', name: 'Fajar', flagged: true, record: { ...inAt, in_flags: 'outside,low_accuracy', out_flags: 'outside' } }),
			row({ status: 'present', name: 'Bayu', record: inAt })
		];
		expect(flagged(rows)).toEqual([{ name: 'Fajar', flags: ['outside', 'low_accuracy'] }]);
	});

	it('finds the earliest start among people not in yet', () => {
		const rows = [
			row({ status: 'not_yet', plan: { kind: 'shift', shift_name: 'Siang', schedule: { start_min: 780, end_min: 1260 } } }),
			row({ status: 'not_yet', plan: { kind: 'shift', shift_name: 'Pagi', schedule: { start_min: 480, end_min: 960 } } }),
			row({ status: 'present', record: inAt, plan: { kind: 'shift', shift_name: 'Subuh', schedule: { start_min: 300, end_min: 780 } } })
		];
		expect(earliestStart(rows)).toEqual({ min: 480, shift: 'Pagi' });
		expect(earliestStart([])).toBeNull();
	});

	it('counts days between dates across months', () => {
		expect(daysBetween('2026-12-10', '2027-01-03')).toBe(24);
		expect(daysBetween('2026-12-10', '2026-12-08')).toBe(-2);
	});
});
