import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { adminNav, adminTabs, employeeTabs, isActive } from './nav.js';
import { iconNames } from './icons.js';
import { translate } from '../i18n/index.svelte.js';

describe('isActive', () => {
	it('matches the home route only exactly', () => {
		expect(isActive('/', '/')).toBe(true);
		expect(isActive('/', '/employees')).toBe(false);
	});
	it('matches a section and its subpages', () => {
		expect(isActive('/employees', '/employees')).toBe(true);
		expect(isActive('/employees', '/employees/12')).toBe(true);
		expect(isActive('/employees', '/employees/')).toBe(true);
		expect(isActive('/employees', '/employees-old')).toBe(false);
		expect(isActive('/me', '/me/attendance')).toBe(true);
	});
	it('can be limited to the exact path', () => {
		expect(isActive('/me', '/me/attendance', true)).toBe(false);
		expect(isActive('/me', '/me/', true)).toBe(true);
	});
});

describe('navigation presets', () => {
	it('match the Figma components', () => {
		expect(adminNav.map((i) => translate('id', i.label))).toEqual([
			'Beranda',
			'Karyawan',
			'Kehadiran',
			'Pengajuan',
			'Gaji',
			'Pengumuman',
			'Pengaturan'
		]);
		expect(employeeTabs.map((i) => translate('id', i.label))).toEqual([
			'Beranda',
			'Kehadiran',
			'Pengajuan',
			'Slip',
			'Profil'
		]);
		expect(adminTabs.map((i) => translate('id', i.label))).toEqual([
			'Beranda',
			'Karyawan',
			'Pengajuan',
			'Kehadiran',
			'Lainnya'
		]);
	});

	it('covers every icon listed in docs/design/README.md', () => {
		const readme = readFileSync(
			join(import.meta.dirname, '..', '..', '..', '..', 'docs', 'design', 'README.md'),
			'utf8'
		);
		const line = readme.split('\n').find((l) => l.startsWith('Ikon yang dipakai:'));
		const figma = (line ?? '')
			.replace('Ikon yang dipakai:', '')
			.replace(/\.$/, '')
			.split(',')
			.map((s) => s.trim())
			.filter(Boolean);
		expect(figma.length).toBeGreaterThan(70);
		expect(figma.filter((name) => !(iconNames as string[]).includes(name))).toEqual([]);
	});
});
