import { describe, expect, it } from 'vitest';
import {
	accountState,
	addMonths,
	contractState,
	daysBetween,
	filterEmployees,
	formatPhone,
	groupByLocation,
	latestContractEnd,
	maskAccount,
	monthsSpan,
	nextWarningLevel,
	overtimeMinutes,
	waShareUrl
} from './logic.js';
import type { EmployeeRow } from './types.js';

const row = (o: Partial<EmployeeRow>): EmployeeRow => ({
	id: 1,
	user_id: 1,
	name: 'A',
	phone: null,
	email: null,
	employee_no: null,
	position: 'Kasir',
	location_id: 1,
	location_name: 'Toko Pusat',
	employment_type: 'permanent',
	join_date: '2024-01-01',
	active: true,
	has_photo: false,
	has_password: true,
	invite_pending: false,
	active_warning: null,
	is_admin: false,
	contract_end: null,
	...o
});

describe('dates', () => {
	it('counts days across months and years', () => {
		expect(daysBetween('2026-12-10', '2027-01-11')).toBe(32);
		expect(daysBetween('2026-12-10', '2026-12-09')).toBe(-1);
	});
	it('marks contracts ending within 30 days', () => {
		expect(contractState('2027-01-11', '2026-12-10')).toEqual({ days: 32, soon: false, ended: false });
		expect(contractState('2027-01-09', '2026-12-10')?.soon).toBe(true);
		expect(contractState('2026-12-10', '2026-12-10')?.soon).toBe(true);
		expect(contractState('2026-12-01', '2026-12-10')?.ended).toBe(true);
		expect(contractState(null, '2026-12-10')).toBeNull();
	});
	it('adds months like the server (clamped day)', () => {
		expect(addMonths('2026-12-10', 6)).toBe('2027-06-10');
		expect(addMonths('2026-08-31', 6)).toBe('2027-02-28');
		expect(addMonths('2027-08-31', 6)).toBe('2028-02-29');
		expect(monthsSpan('2026-12-03', '2027-06-03')).toBe(6);
		expect(monthsSpan('2026-12-03', '2027-06-05')).toBeNull();
	});
});

describe('employees', () => {
	it('derives the account state', () => {
		expect(accountState({ active: true, has_password: false, is_admin: false, invite_pending: true })).toBe('invited');
		expect(accountState({ active: true, has_password: false, is_admin: false, invite_pending: false })).toBe('not_invited');
		expect(accountState({ active: true, has_password: true, is_admin: true, invite_pending: false })).toBe('admin');
		expect(accountState({ active: true, has_password: true, is_admin: false, invite_pending: false })).toBe('active');
		expect(accountState({ active: false, has_password: true, is_admin: false, invite_pending: false })).toBe('inactive');
	});
	it('filters, searches and sorts', () => {
		const rows = [
			row({ id: 1, name: 'budi', join_date: '2023-01-01' }),
			row({ id: 2, name: 'Agus', position: 'Kurir', join_date: '2025-01-01', location_id: 2, location_name: 'Cabang' }),
			row({ id: 3, name: 'Citra', active: false })
		];
		const base = { q: '', status: 'active' as const, location: null, type: '', sort: 'name' as const };
		expect(filterEmployees(rows, base).map((r) => r.id)).toEqual([2, 1]);
		expect(filterEmployees(rows, { ...base, q: 'kur' }).map((r) => r.id)).toEqual([2]);
		expect(filterEmployees(rows, { ...base, location: 1 }).map((r) => r.id)).toEqual([1]);
		expect(filterEmployees(rows, { ...base, sort: 'join_old' }).map((r) => r.id)).toEqual([1, 2]);
		expect(filterEmployees(rows, { ...base, status: 'inactive' }).map((r) => r.id)).toEqual([3]);
		expect(groupByLocation(filterEmployees(rows, base)).map((g) => [g.name, g.rows.length])).toEqual([
			['Toko Pusat', 1],
			['Cabang', 1]
		]);
	});
	it('suggests the next warning level from active ones', () => {
		expect(nextWarningLevel([])).toBe(1);
		expect(nextWarningLevel([{ level: 1, active: true }])).toBe(2);
		expect(nextWarningLevel([{ level: 2, active: false }])).toBe(1);
		expect(nextWarningLevel([{ level: 3, active: true }])).toBe(3);
	});
	it('picks the latest contract end', () => {
		expect(
			latestContractEnd([
				{ doc_type: 'contract', contract_end: '2026-01-11' },
				{ doc_type: 'contract', contract_end: '2027-01-11' },
				{ doc_type: 'id_card', contract_end: null }
			])
		).toBe('2027-01-11');
		expect(latestContractEnd([])).toBeNull();
	});
});

describe('misc', () => {
	it('masks bank accounts', () => {
		expect(maskAccount('2231 0044 55')).toBe('2231 ••••');
		expect(maskAccount(null)).toBe('');
	});
	it('sums overtime in a month, wrapping past midnight', () => {
		const rows = [
			{ start_date: '2026-12-02', start_min: 17 * 60, end_min: 19 * 60 },
			{ start_date: '2026-12-05', start_min: 23 * 60, end_min: 60 },
			{ start_date: '2026-11-30', start_min: 0, end_min: 600 }
		];
		expect(overtimeMinutes(rows, '2026-12')).toBe(240);
	});
	it('formats stored phone numbers', () => {
		expect(formatPhone('6281388204471')).toBe('0813-8820-4471');
		expect(formatPhone('628123456789')).toBe('0812-3456-789');
		expect(formatPhone('nur@example.com')).toBe('nur@example.com');
		expect(formatPhone(null)).toBe('');
	});
	it('builds a WhatsApp share link', () => {
		expect(waShareUrl('Halo & link https://x/i/a')).toBe('https://wa.me/?text=Halo%20%26%20link%20https%3A%2F%2Fx%2Fi%2Fa');
	});
});
