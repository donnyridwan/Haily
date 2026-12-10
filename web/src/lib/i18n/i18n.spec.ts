import { describe, expect, it } from 'vitest';
import {
	catalogsForTest,
	flattenKeys,
	formatDateLong,
	formatRupiah,
	formatTime,
	interpolate,
	translate
} from './index.svelte.js';

describe('catalogs', () => {
	const idKeys = flattenKeys(catalogsForTest.id).sort();
	const enKeys = flattenKeys(catalogsForTest.en).sort();

	it('Indonesian and English have exactly the same keys', () => {
		expect(enKeys).toEqual(idKeys);
	});

	it('have no empty strings', () => {
		for (const locale of ['id', 'en'] as const) {
			for (const key of flattenKeys(catalogsForTest[locale])) {
				expect(translate(locale, key).trim(), `${locale}:${key}`).not.toBe('');
			}
		}
	});

	it('use the same placeholders in both languages', () => {
		const placeholders = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort();
		for (const key of idKeys) {
			expect(placeholders(translate('en', key)), key).toEqual(placeholders(translate('id', key)));
		}
	});
});

describe('translate', () => {
	it('returns the text for the locale', () => {
		expect(translate('id', 'nav.home')).toBe('Beranda');
		expect(translate('en', 'nav.home')).toBe('Home');
	});

	it('falls back to the key when missing', () => {
		expect(translate('en', 'does.not.exist')).toBe('does.not.exist');
	});

	it('interpolates parameters', () => {
		expect(translate('id', 'sidebar.setup_progress', { done: 4, total: 6 })).toBe(
			'4 dari 6 langkah selesai'
		);
		expect(interpolate('{a} dan {b}', { a: 1 })).toBe('1 dan {b}');
	});

	it('translates server error codes', () => {
		expect(translate('id', 'errors.common.not_found')).toBe('Data tidak ditemukan.');
	});
});

describe('formatting', () => {
	it('formats Rupiah per language', () => {
		expect(formatRupiah(4350000, 'id')).toBe('Rp4.350.000');
		expect(formatRupiah(4350000, 'en')).toBe('Rp4,350,000');
		expect(formatRupiah(0, 'id')).toBe('Rp0');
		expect(formatRupiah(-120000, 'id')).toBe('-Rp120.000');
	});

	it('formats 24-hour time in the business time zone', () => {
		const at = new Date(Date.UTC(2026, 11, 10, 1, 0)); // 08.00 WIB
		expect(formatTime(at, 'Asia/Jakarta', 'id')).toBe('08.00');
		expect(formatTime(at, 'Asia/Jakarta', 'en')).toBe('08:00');
		expect(formatTime(at, 'Asia/Makassar', 'id')).toBe('09.00');
		expect(formatTime(at, 'Asia/Jayapura', 'en')).toBe('10:00');
		const lateEvening = new Date(Date.UTC(2026, 11, 10, 16, 5)); // 23.05 WIB
		expect(formatTime(lateEvening, 'Asia/Jakarta', 'id')).toBe('23.05');
	});

	it('uses the business day, not the UTC day', () => {
		const at = new Date(Date.UTC(2026, 11, 9, 18, 0)); // 01.00 WIB on 10 Dec
		expect(formatDateLong(at, 'Asia/Jakarta', 'id')).toBe('Kamis, 10 Desember 2026');
	});
});
