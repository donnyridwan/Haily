/** Pure helpers for the employee screens (no i18n, no fetch: easy to test). */
import type { EmployeeRow, OvertimeRow, WarningRow } from './types.js';

const DAY_MS = 86_400_000;

/** Whole days from `from` to `to` (both `YYYY-MM-DD`); negative when `to` is earlier. */
export function daysBetween(from: string, to: string): number {
	return Math.round((Date.parse(`${to.slice(0, 10)}T00:00:00Z`) - Date.parse(`${from.slice(0, 10)}T00:00:00Z`)) / DAY_MS);
}

/** Contract end relative to today: `soon` from 30 days before the end, `ended` after it. */
export function contractState(end: string | null | undefined, today: string): { days: number; soon: boolean; ended: boolean } | null {
	if (!end) return null;
	const days = daysBetween(today, end);
	return { days, soon: days >= 0 && days <= 30, ended: days < 0 };
}

export type AccountState = 'inactive' | 'admin' | 'active' | 'invited' | 'not_invited';

/** Account column: no password yet means invited (a live link exists) or not invited (none, or it expired). */
export function accountState(e: Pick<EmployeeRow, 'active' | 'has_password' | 'is_admin' | 'invite_pending'>): AccountState {
	if (!e.active) return 'inactive';
	if (!e.has_password) return e.invite_pending ? 'invited' : 'not_invited';
	return e.is_admin ? 'admin' : 'active';
}

/** Add calendar months, clamping the day to the end of the target month (same rule as the server). */
export function addMonths(iso: string, months: number): string {
	const [y, m, d] = iso.split('-').map(Number);
	const total = m - 1 + months;
	const year = y + Math.floor(total / 12);
	const month = (total % 12) + 1;
	const last = new Date(Date.UTC(year, month, 0)).getUTCDate();
	return `${year}-${String(month).padStart(2, '0')}-${String(Math.min(d, last)).padStart(2, '0')}`;
}

/** Whole months between issue and end date when it is an exact month count, else null. */
export function monthsSpan(from: string, to: string): number | null {
	for (let n = 1; n <= 36; n++) if (addMonths(from, n) === to) return n;
	return null;
}

/** Next warning level: one above the highest active warning, at most 3. */
export function nextWarningLevel(warnings: Pick<WarningRow, 'level' | 'active'>[]): number {
	const top = Math.max(0, ...warnings.filter((w) => w.active).map((w) => w.level));
	return Math.min(3, top + 1);
}

/** `2231004455` -> `2231 ••••` (the full number stays in the edit form). */
export function maskAccount(account: string | null | undefined): string {
	const digits = (account ?? '').replace(/\s+/g, '');
	if (!digits) return '';
	return `${digits.slice(0, 4)} ••••`;
}

/** Approved overtime minutes in a month (`YYYY-MM`). Times past midnight wrap to the next day. */
export function overtimeMinutes(rows: OvertimeRow[], month: string): number {
	return rows
		.filter((r) => r.start_date.startsWith(month) && r.start_min !== null && r.end_min !== null)
		.reduce((sum, r) => sum + ((((r.end_min as number) - (r.start_min as number)) % 1440) + 1440) % 1440, 0);
}

export function firstName(name: string): string {
	return name.trim().split(/\s+/)[0] ?? name;
}

/** WhatsApp share link (the person picks the chat). */
export function waShareUrl(text: string): string {
	return `https://wa.me/?text=${encodeURIComponent(text)}`;
}

/** `412 KB`, `1,2 MB`. */
export function fileSize(bytes: number, locale = 'id'): string {
	if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
	return `${(bytes / 1024 / 1024).toLocaleString(locale === 'id' ? 'id-ID' : 'en-US', { maximumFractionDigits: 1 })} MB`;
}

export type ListFilter = { q: string; status: 'active' | 'inactive'; location: number | null; type: string; sort: 'name' | 'join_new' | 'join_old' };

/** Search (name, position, employee number, phone), filters and sort for the list. */
export function filterEmployees(rows: EmployeeRow[], f: ListFilter): EmployeeRow[] {
	const q = f.q.trim().toLowerCase();
	const out = rows.filter(
		(r) =>
			r.active === (f.status === 'active') &&
			(f.location === null || r.location_id === f.location) &&
			(!f.type || r.employment_type === f.type) &&
			(!q || [r.name, r.position, r.employee_no ?? '', r.phone ?? ''].some((v) => v.toLowerCase().includes(q)))
	);
	const byName = (a: EmployeeRow, b: EmployeeRow) => a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
	if (f.sort === 'join_new') return out.sort((a, b) => b.join_date.localeCompare(a.join_date) || byName(a, b));
	if (f.sort === 'join_old') return out.sort((a, b) => a.join_date.localeCompare(b.join_date) || byName(a, b));
	return out.sort(byName);
}

/** Rows grouped per location, in location order. */
export function groupByLocation(rows: EmployeeRow[]): { id: number; name: string; rows: EmployeeRow[] }[] {
	const groups = new Map<number, { id: number; name: string; rows: EmployeeRow[] }>();
	for (const r of rows) {
		const g = groups.get(r.location_id) ?? { id: r.location_id, name: r.location_name, rows: [] };
		g.rows.push(r);
		groups.set(r.location_id, g);
	}
	return [...groups.values()].sort((a, b) => a.id - b.id);
}

/** Latest contract end among documents of type contract. */
export function latestContractEnd(docs: { doc_type: string; contract_end: string | null }[]): string | null {
	return docs.filter((d) => d.doc_type === 'contract' && d.contract_end).reduce<string | null>((max, d) => (!max || d.contract_end! > max ? d.contract_end : max), null);
}

/** Stored `6281388204471` -> `0813-8820-4471` (Indonesian mobile style); other values as they are. */
export function formatPhone(phone: string | null | undefined): string {
	if (!phone) return '';
	if (!/^62\d{8,13}$/.test(phone)) return phone;
	const local = `0${phone.slice(2)}`;
	return [local.slice(0, 4), local.slice(4, 8), local.slice(8)].filter(Boolean).join('-');
}
