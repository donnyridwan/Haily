import { describe, expect, it } from 'vitest';
import { compareVersions, daysSummary, filledRows, formatBytes, parseCoords, tzShort, waLink, waNumber, weekFrom, zoomFor } from './logic.js';

describe('parseCoords', () => {
	it('reads Google Maps links', () => {
		expect(parseCoords('https://www.google.com/maps/@-6.2383,106.9756,17z')).toEqual({ lat: -6.2383, lng: 106.9756 });
		expect(parseCoords('https://maps.google.com/?q=-6.2,106.8')).toEqual({ lat: -6.2, lng: 106.8 });
		expect(
			parseCoords('https://www.google.com/maps/place/Toko/@-6.20,106.80,17z/data=!3m1!4b1!4m6!3m5!8m2!3d-6.2391!4d106.9762')
		).toEqual({ lat: -6.2391, lng: 106.9762 });
		expect(parseCoords('https://www.google.com/maps/search/?api=1&query=-6.1%2C106.7')).toEqual({ lat: -6.1, lng: 106.7 });
	});
	it('reads OpenStreetMap links and plain pairs', () => {
		expect(parseCoords('https://www.openstreetmap.org/?mlat=-6.3&mlon=107.1#map=17')).toEqual({ lat: -6.3, lng: 107.1 });
		expect(parseCoords(' -6.2383, 106.9756 ')).toEqual({ lat: -6.2383, lng: 106.9756 });
		expect(parseCoords('-6.2383 106.9756')).toEqual({ lat: -6.2383, lng: 106.9756 });
	});
	it('rejects text without valid coordinates', () => {
		expect(parseCoords('https://maps.app.goo.gl/abc123')).toBeNull();
		expect(parseCoords('Jl. Raya Bekasi No. 12')).toBeNull();
		expect(parseCoords('95, 200')).toBeNull();
	});
});

describe('daysSummary', () => {
	const label = (d: number) => ['', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'][d];
	it('joins consecutive days into a range', () => {
		expect(daysSummary([1, 2, 3, 4, 5, 6], label)).toBe('Sen–Sab');
		expect(daysSummary([6, 1, 2, 3, 4, 5], label)).toBe('Sen–Sab');
	});
	it('lists short runs and gaps', () => {
		expect(daysSummary([1, 3, 5], label)).toBe('Sen, Rab, Jum');
		expect(daysSummary([1, 2, 4, 5, 6], label)).toBe('Sen, Sel, Kam–Sab');
		expect(daysSummary([], label)).toBe('');
	});
});

describe('weekFrom', () => {
	it('sets the same hours on the selected days and keeps the rest off', () => {
		const week = weekFrom([1, 2, 3, 4, 5, 6], 480, 1020);
		expect(week).toHaveLength(7);
		expect(week[0]).toEqual({ weekday: 1, is_workday: true, start_min: 480, end_min: 1020 });
		expect(week[6]).toEqual({ weekday: 7, is_workday: false, start_min: 480, end_min: 1020 });
	});
	it('keeps the stored hours of days that are off', () => {
		const base = [{ weekday: 7, is_workday: true, start_min: 600, end_min: 900 }];
		expect(weekFrom([1], 480, 1020, base)[6]).toEqual({ weekday: 7, is_workday: false, start_min: 600, end_min: 900 });
	});
});

describe('WhatsApp links', () => {
	it('turns local numbers into international ones', () => {
		expect(waNumber('0812-1111-2233')).toBe('6281211112233');
		expect(waNumber('+62 812 1111')).toBe('628121111');
	});
	it('encodes the message', () => {
		expect(waLink('Halo Rina & co', '0812')).toBe('https://wa.me/62812?text=Halo%20Rina%20%26%20co');
		expect(waLink('x')).toBe('https://wa.me/?text=x');
	});
});

describe('compareVersions', () => {
	it('compares numerically and ignores the v prefix', () => {
		expect(compareVersions('v1.5.0', '1.4.2')).toBeGreaterThan(0);
		expect(compareVersions('0.1.0', 'v0.10.0')).toBeLessThan(0);
		expect(compareVersions('1.2', '1.2.0')).toBe(0);
		expect(compareVersions('1.2.0-beta.1', '1.2.0')).toBe(0);
	});
});

describe('formatBytes', () => {
	it('uses binary units and the locale separator', () => {
		expect(formatBytes(512)).toBe('512 B');
		expect(formatBytes(48 * 1024 * 1024)).toBe('48 MB');
		expect(formatBytes(1.2 * 1024 ** 3, 'id')).toBe('1,2 GB');
		expect(formatBytes(1.2 * 1024 ** 3, 'en')).toBe('1.2 GB');
	});
});

describe('misc', () => {
	it('names the time zones', () => {
		expect(tzShort('Asia/Jakarta')).toBe('WIB');
		expect(tzShort('Asia/Makassar')).toBe('WITA');
		expect(tzShort('Asia/Jayapura')).toBe('WIT');
	});
	it('finds filled and partly filled invite rows', () => {
		const r = filledRows([
			{ name: 'Rina', phone: '0813', position: 'Kasir' },
			{ name: '', phone: '', position: '' },
			{ name: 'Fajar', phone: '', position: '' }
		]);
		expect(r.rows).toEqual([{ name: 'Rina', phone: '0813', position: 'Kasir' }]);
		expect(r.partial).toEqual([2]);
	});
});

describe('zoomFor', () => {
	it('zooms out for bigger radii so the circle fits', () => {
		expect(zoomFor(50, -6.2, 190)).toBe(18);
		expect(zoomFor(100, -6.2, 190)).toBe(17);
		expect(zoomFor(150, -6.2, 190)).toBe(16);
		expect(zoomFor(500, -6.2, 190)).toBeLessThan(zoomFor(100, -6.2, 190));
		expect(zoomFor(100000, -6.2, 190)).toBe(10);
	});
});
