import { describe, expect, it } from 'vitest';
import { clockOffset, distanceM, flagList, formatMeters, placeCheck, placeState, serverNow, tsMinutes, getMockFlag } from './clock.js';
import { cellValue, daysInMonth, hours, isOvernight, planLabel, shiftMonth, shortRange, swatch, weekDates, weekday } from './week.js';
import { i18n } from '#lib/i18n/index.js';
import { groupRows, matches, type Filters } from './daily.js';
import type { DailyRow, Plan } from './types.js';

describe('server clock', () => {
	it('uses the midpoint of the request as the moment the server stamped', () => {
		// Phone clock is 5 minutes behind; the request took 400 ms.
		const sent = Date.parse('2026-12-10T00:43:00.000Z');
		const received = sent + 400;
		const offset = clockOffset('2026-12-10T00:48:00.200Z', sent, received);
		expect(offset).toBe(5 * 60 * 1000);
		expect(serverNow(offset, received + 1000).toISOString()).toBe('2026-12-10T00:48:01.400Z');
	});

	it('ignores an unreadable server time', () => {
		expect(clockOffset('nope', 0, 10)).toBe(0);
	});

	it('reads minutes in the business time zone, not the device zone', () => {
		expect(tsMinutes('2026-12-10T01:21:00Z', 'Asia/Jakarta')).toBe(8 * 60 + 21);
		expect(tsMinutes('2026-12-10T01:21:00Z', 'Asia/Jayapura')).toBe(10 * 60 + 21);
	});

	it('never reports a mock location from the web', () => {
		expect(getMockFlag()).toBe(false);
	});
});

describe('distance', () => {
	it('matches the server haversine', () => {
		// 0.0002° latitude ≈ 22 m (server test expects 22).
		expect(Math.round(distanceM(-6.2002, 106.8, -6.2, 106.8))).toBe(22);
	});

	it('formats metres and kilometres per language', () => {
		expect(formatMeters(24.4, 'id')).toBe('24 m');
		expect(formatMeters(1240, 'id')).toBe('1,2 km');
		expect(formatMeters(1240, 'en')).toBe('1.2 km');
		expect(formatMeters(null, 'en')).toBe('–');
	});

	it('checks the radius only when both points are known', () => {
		const place = { lat: -6.2, lng: 106.8, radius_m: 100 };
		expect(placeCheck({ lat: -6.2002, lng: 106.8, accuracy: 10 }, place)).toEqual({ distance: 22, inside: true });
		expect(placeCheck({ lat: -6.203, lng: 106.8, accuracy: 10 }, place)?.inside).toBe(false);
		expect(placeCheck(null, place)).toBeNull();
		expect(placeCheck({ lat: 1, lng: 1, accuracy: 1 }, { lat: null, lng: null, radius_m: 100 })).toBeNull();
	});

	it('turns flags into a place state', () => {
		expect(flagList('outside, mock')).toEqual(['outside', 'mock']);
		expect(flagList('')).toEqual([]);
		expect(placeState(null, '', null)).toBe('empty');
		expect(placeState('t', 'no_location', null)).toBe('none');
		expect(placeState('t', 'outside', -6)).toBe('outside');
		expect(placeState('t', 'low_accuracy', -6)).toBe('ok');
	});
});

describe('week and month', () => {
	it('lists the 7 days of a week and their weekday numbers', () => {
		const days = weekDates('2026-12-07');
		expect(days[0]).toBe('2026-12-07');
		expect(days[6]).toBe('2026-12-13');
		expect(weekday('2026-12-07')).toBe(1);
		expect(weekday('2026-12-13')).toBe(7);
	});

	it('moves between months across years', () => {
		expect(shiftMonth('2026-12', 1)).toBe('2027-01');
		expect(shiftMonth('2027-01', -1)).toBe('2026-12');
		expect(shiftMonth('2026-03', -14)).toBe('2025-01');
		expect(daysInMonth('2028-02')).toBe(29);
	});

	it('detects overnight shifts', () => {
		expect(isOvernight(22 * 60, 6 * 60)).toBe(true);
		expect(isOvernight(8 * 60, 17 * 60)).toBe(false);
	});

	it('formats shift hours per language', () => {
		expect(hours({ start_min: 480, end_min: 1020 }, 'id')).toBe('08.00–17.00');
		expect(hours({ start_min: 1320, end_min: 360 }, 'en', ' – ')).toBe('22:00 – 06:00');
		expect(hours(null)).toBe('');
	});

	it('maps a planned day to a schedule cell value', () => {
		const p = (kind: Plan['kind'], shift_id: number | null = null): Plan => ({ kind, shift_id, shift_name: null, schedule: null });
		expect(cellValue(p('shift', 4))).toBe(4);
		expect(cellValue(p('off'))).toBe('off');
		expect(cellValue(p('default'))).toBe('default');
	});

	it('names a planned day, holidays by their own name', () => {
		i18n.locale = 'id';
		const sched = { start_min: 480, end_min: 1020 };
		expect(planLabel({ kind: 'shift', shift_id: 1, shift_name: 'Pagi', schedule: sched }, true)).toBe('Pagi 08.00–17.00');
		expect(planLabel({ kind: 'default', shift_id: null, shift_name: null, schedule: sched })).toBe('Jam kerja');
		expect(planLabel({ kind: 'holiday', shift_id: null, shift_name: null, schedule: null, holiday: 'Natal' }, true)).toBe('Natal');
		expect(planLabel({ kind: 'off', shift_id: null, shift_name: null, schedule: null })).toBe('Libur');
	});

	it('gives each shift a stable decoration color', () => {
		expect(swatch({ kind: 'shift', shift_id: 9 }, [9, 3])).toBe('bg-surface-violet-2');
		expect(swatch({ kind: 'shift', shift_id: 3 }, [9, 3])).toBe('bg-surface-blue-2');
		expect(swatch({ kind: 'off', shift_id: null }, [])).toBe('bg-surface-gray-2');
	});
});

describe('daily recap', () => {
	const row = (name: string, extra: Partial<DailyRow>): DailyRow => ({
		employee_id: name.length,
		name,
		position: '',
		has_photo: false,
		location_id: 1,
		location_name: 'Toko',
		plan: { kind: 'default', shift_id: null, shift_name: null, schedule: { start_min: 480, end_min: 1020 } },
		record: null,
		status: 'present',
		missing_out: false,
		flagged: false,
		attention: false,
		previous: null,
		...extra
	});
	const rec = { in_at: '2026-12-10T01:00:00Z', corrected: false } as DailyRow['record'];
	const none: Filters = { tile: null, status: '', shift: '', corrected: false };

	it('puts people who need attention first, absent before late before flagged', () => {
		const rows = [
			row('Ani', { record: rec, status: 'present' }),
			row('Budi', { record: rec, status: 'late', attention: true }),
			row('Cici', { record: rec, flagged: true, attention: true }),
			row('Dedi', { status: 'not_yet', attention: true }),
			row('Eka', { status: 'off', plan: { kind: 'off', shift_id: null, shift_name: null, schedule: null } })
		];
		const g = groupRows(rows, none);
		expect(g.attention.map((r) => r.name)).toEqual(['Dedi', 'Budi', 'Cici']);
		expect(g.clockedIn.map((r) => r.name)).toEqual(['Ani']);
		expect(g.other.map((r) => r.name)).toEqual(['Eka']);
	});

	it('filters by tile, status and corrected', () => {
		const late = row('Budi', { record: rec, status: 'late', attention: true });
		const absent = row('Dedi', { status: 'absent', attention: true });
		expect(matches(late, { ...none, tile: 'late' })).toBe(true);
		expect(matches(absent, { ...none, tile: 'late' })).toBe(false);
		expect(matches(absent, { ...none, tile: 'not_in' })).toBe(true);
		expect(matches(late, { ...none, tile: 'clocked_in' })).toBe(true);
		expect(matches(late, { ...none, corrected: true })).toBe(false);
		expect(matches(absent, { ...none, status: 'absent' })).toBe(true);
	});
});

describe('short ranges', () => {
	it('drops the repeated month', () => {
		const fmt = (iso: string) => `${Number(iso.slice(8, 10))} Des`;
		expect(shortRange('2026-12-22', '2026-12-24', fmt)).toBe('22–24 Des');
		expect(shortRange('2026-12-22', '2026-12-22', fmt)).toBe('22 Des');
		expect(shortRange('2026-11-30', '2026-12-02', fmt)).toBe('30 Des – 2 Des');
	});
});
