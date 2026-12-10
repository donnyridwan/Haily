import { afterEach, describe, expect, it } from 'vitest';
import { i18n } from '#lib/i18n/index.svelte.js';
import { detailWhen, firstName, listWhen, when } from './when.js';

const TZ = 'Asia/Jakarta';
// 10 Dec 2026, 09:00 in Jakarta (UTC+7).
const NOW = new Date('2026-12-10T02:00:00Z');

describe('announcement when', () => {
	afterEach(() => i18n.set('id'));

	it('uses the business time zone for the day boundary', () => {
		// 9 Dec 23:30 UTC is already 10 Dec 06:30 in Jakarta.
		expect(when('2026-12-09T23:30:00Z', TZ, NOW)).toEqual({ day: 'today', date: '2026-12-10', time: '06.30' });
		expect(when('2026-12-09T10:00:00Z', TZ, NOW).day).toBe('yesterday');
		expect(when('2026-12-02T01:00:00Z', TZ, NOW)).toMatchObject({ day: 'date', date: '2 Des' });
		expect(when('2025-12-02T01:00:00Z', TZ, NOW).date).toBe('2 Des 2025');
	});

	it('formats list and detail labels per locale', () => {
		expect(listWhen('2026-12-10T00:40:00Z', TZ, NOW)).toBe('Hari ini, 07.40');
		expect(listWhen('2026-12-09T00:40:00Z', TZ, NOW)).toBe('Kemarin');
		expect(detailWhen('2026-12-10T00:40:00Z', TZ, NOW)).toBe('hari ini 07.40');
		i18n.set('en');
		expect(listWhen('2026-12-10T00:40:00Z', TZ, NOW)).toBe('Today, 07:40');
		expect(detailWhen('2026-12-02T00:40:00Z', TZ, NOW)).toBe('2 Dec, 07:40');
	});

	it('takes the first name of the author', () => {
		expect(firstName('Hendra Wijaya')).toBe('Hendra');
		expect(firstName(null)).toBe('–');
	});
});
