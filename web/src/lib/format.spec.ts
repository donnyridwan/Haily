import { describe, expect, it } from 'vitest';
import { i18n } from '#lib/i18n/index.svelte.js';
import { addDays, formatAge, formatHM, formatRange, parseHM, toTimeInput, weekStart } from './format.js';

describe('format', () => {
	it('moves across months and finds Monday', () => {
		expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
		expect(weekStart('2026-12-10')).toBe('2026-12-07');
		expect(weekStart('2026-12-07')).toBe('2026-12-07');
		expect(weekStart('2026-12-13')).toBe('2026-12-07');
	});

	it('converts minutes and time inputs', () => {
		expect(formatHM(480, 'id')).toBe('08.00');
		expect(formatHM(1530, 'en')).toBe('01:30');
		expect(parseHM('17:05')).toBe(1025);
		expect(parseHM('25:00')).toBeNull();
		expect(toTimeInput(1025)).toBe('17:05');
	});

	it('formats ranges and ages', () => {
		i18n.set('id');
		expect(formatRange('2026-12-22', '2026-12-24')).toBe('22–24 Des 2026');
		const now = new Date('2026-12-10T05:00:00Z');
		expect(formatAge('2026-12-10T04:44:00Z', 'Asia/Jakarta', now)).toBe('16 mnt');
		expect(formatAge('2026-12-09T05:00:00Z', 'Asia/Jakarta', now)).toBe('Kemarin');
	});
});
