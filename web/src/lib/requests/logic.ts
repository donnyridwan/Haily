/** Display helpers for requests. Business rules (work days, balance) come from the server. */
import type { BadgeTone } from '#lib/components/status.js';
import type { IconName } from '#lib/components/icons.js';
import { formatPhone } from '#lib/employees/logic.js';
import { formatDate, formatDuration, formatHM, isoDate, addDays, formatClock } from '#lib/format.js';
import { formatRupiah, t } from '#lib/i18n/index.js';
import { PROFILE_FIELDS, type Balance, type CorrectionPayload, type Draft, type FormKind, type Kind, type ProfilePayload, type RequestRow } from './types.js';

/** Minutes of overtime; an end before the start crosses midnight. */
export function overtimeMinutes(start: number, end: number): number {
	return (((end - start) % 1440) + 1440) % 1440;
}

/** Built-in types have a code and no name; custom ones (or renamed ones) have a name. */
export function leaveTypeLabel(code: string | null | undefined, name: string | null | undefined): string {
	if (name?.trim()) return name;
	if (code) return t(`requests.leave_type.${code}`);
	return t('request_kind.leave');
}

export function categoryLabel(code: string | null | undefined, name: string | null | undefined): string {
	if (name?.trim()) return name;
	if (code) return t(`requests.category.${code}`);
	return '';
}

type RowLike = Pick<
	RequestRow,
	'kind' | 'leave_type_code' | 'leave_type_name' | 'leave_category' | 'category_code' | 'category_name' | 'start_date' | 'end_date' | 'start_min' | 'end_min' | 'amount'
> & { payload?: RequestRow['payload'] };

/** `sick` for sick-type permits, otherwise the kind. Drives icons and badges. */
export function visualKind(row: Pick<RequestRow, 'kind' | 'leave_category'>): Kind | 'sick' {
	return row.kind === 'permit' && row.leave_category === 'sick' ? 'sick' : row.kind;
}

const ICONS: Record<Kind | 'sick', IconName> = { leave: 'sun', permit: 'calendar', sick: 'heart', overtime: 'timer', reimbursement: 'receipt', correction: 'clock', profile: 'user' };
const TONES: Record<Kind | 'sick', BadgeTone> = { leave: 'green', permit: 'gray', sick: 'gray', overtime: 'amber', reimbursement: 'blue', correction: 'gray', profile: 'blue' };

export const kindIcon = (row: Pick<RequestRow, 'kind' | 'leave_category'>): IconName => ICONS[visualKind(row)];
export const kindTone = (row: Pick<RequestRow, 'kind' | 'leave_category'>): BadgeTone => TONES[visualKind(row)];

/** Short word for the type badge: Cuti, Izin, Sakit, Lembur, Reimbursement. */
export function kindLabel(row: Pick<RequestRow, 'kind' | 'leave_category'>): string {
	return t(`requests.badge.${visualKind(row)}`);
}

/** Type name: "Cuti tahunan", "Sakit", "Lembur", "Reimbursement transportasi". */
export function typeName(row: RowLike): string {
	switch (row.kind) {
		case 'leave':
		case 'permit':
			return leaveTypeLabel(row.leave_type_code, row.leave_type_name);
		case 'overtime':
			return t('request_kind.overtime');
		case 'reimbursement': {
			const c = categoryLabel(row.category_code, row.category_name);
			if (!c) return t('request_kind.reimbursement');
			const s = t('requests.reimbursement_of', { category: c.toLocaleLowerCase() });
			return s.charAt(0).toLocaleUpperCase() + s.slice(1);
		}
		case 'correction':
		case 'profile':
			return t(`request_kind.${row.kind}`);
	}
}

/** "Masuk 07.52 · Pulang belum absen" and "Pulang 17.05" for a correction request. */
export function correctionSummary(row: Pick<RequestRow, 'start_min' | 'end_min'> & { payload?: RequestRow['payload'] }): { recorded: string; requested: string } {
	const p = row.payload as CorrectionPayload | null;
	const side = (key: 'in' | 'out', min: number | null | undefined) =>
		`${t(`requests.correction.${key}`)} ${min == null ? t('requests.correction.missing') : formatHM(min)}`;
	const which = p?.which ?? 'out';
	return {
		recorded: `${side('in', p?.recorded.in_min)} · ${side('out', p?.recorded.out_min)}`,
		requested: side(which, which === 'in' ? row.start_min : row.end_min)
	};
}

/** Changed employee data, in form order: label, old value, new value. */
export function profileChanges(row: { payload?: RequestRow['payload'] }): { field: string; label: string; from: string; to: string }[] {
	const changes = (row.payload as ProfilePayload | null)?.changes ?? {};
	return PROFILE_FIELDS.filter((f) => f in changes).map((f) => ({
		field: f,
		label: t(`requests.profile_field.${f}`),
		from: (f === 'phone' ? formatPhone(changes[f]?.from) : changes[f]?.from) || '–',
		to: (f === 'phone' ? formatPhone(changes[f]?.to) : changes[f]?.to) || '–'
	}));
}

/** "a", "a & b", "a, b & c". */
function joinAnd(items: string[]): string {
	return items.length < 2 ? (items[0] ?? '') : `${items.slice(0, -1).join(', ')} & ${items[items.length - 1]}`;
}

/** `22–24 Des`, `9 Des`, `30 Des – 2 Jan` (no year). */
export function shortRange(start: string, end: string): string {
	if (start === end) return formatDate(start, { year: false });
	if (start.slice(0, 7) === end.slice(0, 7)) return `${Number(start.slice(8, 10))}–${formatDate(end, { year: false })}`;
	return `${formatDate(start, { year: false })} – ${formatDate(end, { year: false })}`;
}

/** Long range with weekdays: `Sen, 22 Des – Rab, 24 Des 2026`. */
export function longRange(start: string, end: string): string {
	if (start === end) return formatDate(start, { weekday: true });
	const sameYear = start.slice(0, 4) === end.slice(0, 4);
	return `${formatDate(start, { weekday: true, year: !sameYear })} – ${formatDate(end, { weekday: true })}`;
}

export function timeRange(row: Pick<RequestRow, 'start_min' | 'end_min'>): string {
	return `${formatHM(row.start_min)}–${formatHM(row.end_min)}`;
}

/** What the request is about: dates, date + hours, or the amount. */
export function requestWhen(row: RowLike): string {
	switch (row.kind) {
		case 'overtime':
			return `${formatDate(row.start_date, { year: false })} ${timeRange(row)}`;
		case 'reimbursement':
			return formatRupiah(row.amount ?? 0);
		case 'correction':
			return formatDate(row.start_date, { weekday: true, year: false });
		case 'profile':
			return joinAnd(profileChanges(row).map((c) => c.label.toLocaleLowerCase()));
		default:
			return shortRange(row.start_date, row.end_date);
	}
}

/** List title: "Cuti tahunan · 22–24 Des", "Lembur · 9 Des 17.00–20.00". */
export function requestTitle(row: RowLike): string {
	return `${typeName(row)} · ${requestWhen(row)}`;
}

/** Signed number with a real minus sign (U+2212). */
export function signed(n: number): string {
	return n < 0 ? `−${-n}` : String(n);
}

/** "hari ini" / "kemarin" / "8 Des" for a timestamp, in the business time zone. */
export function dayWord(ts: string, tz: string, now: Date = new Date()): string {
	const day = isoDate(new Date(ts), tz);
	const today = isoDate(now, tz);
	if (day === today) return t('requests.when_today');
	if (day === addDays(today, -1)) return t('requests.when_yesterday');
	return formatDate(day, { year: day.slice(0, 4) !== today.slice(0, 4) });
}

/** "hari ini 07.30" / "8 Des 10.12". */
export function dayTime(ts: string, tz: string, now: Date = new Date()): string {
	return `${dayWord(ts, tz, now)} ${formatClock(ts, tz)}`;
}

/** Can the form ask the server for a preview (work days and balance)? */
export function previewReady(d: Draft): boolean {
	return (d.kind === 'leave' || d.kind === 'permit') && !!d.leave_type_id && !!d.start_date && !!d.end_date && d.end_date >= d.start_date;
}

/** Is the form complete enough to send? The server still validates everything. */
export function draftComplete(d: Draft, opts: { receiptRequired?: boolean } = {}): boolean {
	switch (d.kind) {
		case 'leave':
		case 'permit':
			return previewReady(d);
		case 'overtime':
			return !!d.start_date && !!d.start_time && !!d.end_time && d.start_time !== d.end_time && !!d.reason.trim();
		case 'reimbursement':
			return !!d.category_id && !!d.start_date && d.amount > 0 && (!opts.receiptRequired || !!d.file);
	}
}

/** Multipart fields for POST /me/requests, /requests and /requests/preview. */
export function draftFields(d: Draft, extra: { employee_id?: number | null; withFile?: boolean } = {}) {
	const ranged = d.kind === 'leave' || d.kind === 'permit';
	return {
		employee_id: extra.employee_id ?? null,
		kind: d.kind,
		leave_type_id: ranged ? d.leave_type_id : null,
		start_date: d.start_date,
		end_date: ranged ? d.end_date : null,
		start_time: d.kind === 'overtime' ? d.start_time : null,
		end_time: d.kind === 'overtime' ? d.end_time : null,
		amount: d.kind === 'reimbursement' ? d.amount : null,
		category_id: d.kind === 'reimbursement' ? d.category_id : null,
		reason: d.reason.trim() || null,
		file: extra.withFile === false ? null : d.file
	};
}

export function emptyDraft(kind: FormKind, today: string): Draft {
	return { kind, leave_type_id: null, start_date: today, end_date: today, start_time: '', end_time: '', amount: 0, category_id: null, reason: '', file: null };
}

/** `840 KB`, `1,2 MB`. */
export function fileSize(bytes: number): string {
	if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
	return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

export const isImageName = (name: string | null | undefined) => !!name && /\.(jpe?g|png|webp|gif)$/i.test(name);

/**
 * Balance in the form: days still free (approved and pending requests taken off)
 * and what is left if this request is approved too.
 */
export function formBalance(b: Balance, days: number): { before: number; after: number } {
	const before = b.remaining - b.pending;
	return { before, after: before - days };
}

/**
 * Balance on a pending request's detail: its own days are already counted as pending,
 * so "before" adds them back. Null for decided requests (the balance is final).
 */
export function pendingBalance(b: Balance, days: number, status: string): { before: number; after: number } | null {
	if (status !== 'pending') return null;
	const after = b.remaining - b.pending;
	return { before: after + days, after };
}

const firstName = (name: string) => name.split(' ')[0];

/** Second line of an admin inbox row; `warn` marks an over-quota request. */
export function inboxSummary(r: RequestRow): { text: string; warn?: boolean } {
	if (r.status === 'pending') {
		if (r.over_quota) return { text: t('requests.list.over_quota'), warn: true };
		const extra = r.attachment_name ? (r.kind === 'reimbursement' ? t('requests.list.receipt') : t('requests.list.attached')) : '';
		return { text: [r.reason, extra].filter(Boolean).join(' · ') };
	}
	if (r.on_behalf) return { text: t('requests.list.on_behalf', { admin: r.decided_by_name ?? '', name: firstName(r.employee_name) }) };
	if (r.status === 'cancelled') return { text: t('requests.list.cancelled', { name: firstName(r.employee_name) }) };
	if (r.status === 'rejected') return { text: r.decision_note ? t('requests.list.rejected_note', { note: r.decision_note }) : t('requests.list.rejected', { name: r.decided_by_name ?? '' }) };
	const name = r.decided_by_name ?? '';
	if (r.kind === 'reimbursement') return { text: t(r.paid_at ? 'requests.list.approved_paid' : 'requests.list.approved_unpaid', { name }) };
	return { text: t('requests.list.approved', { name }) };
}

/** Second line of a row in the employee's own list. */
export function myRequestMeta(r: RequestRow, tz: string, now: Date = new Date()): string {
	if (r.status === 'cancelled') return t('requests.my.cancelled_by_you');
	switch (r.kind) {
		case 'overtime':
			return formatDuration(overtimeMinutes(r.start_min ?? 0, r.end_min ?? 0));
		case 'reimbursement': {
			const date = shortRange(r.start_date, r.start_date);
			if (r.status !== 'approved') return date;
			return `${date} · ${(r.paid_at ? t('status.paid') : t('status.unpaid')).toLocaleLowerCase()}`;
		}
		default:
			if (r.status === 'pending') return t('requests.my.days_submitted', { n: r.days, when: dayWord(r.created_at, tz, now) });
			if (r.status === 'rejected' && r.decision_note) return r.decision_note;
			return r.reason || (r.attachment_name ? t('requests.list.attached') : t('common.days', { n: r.days }));
	}
}

/** Where "request again" leads: corrections and data changes have their own forms. */
export function againHref(r: Pick<RequestRow, 'id' | 'kind' | 'start_date'>): string {
	if (r.kind === 'correction') return `/me/attendance/${r.start_date}/correct`;
	if (r.kind === 'profile') return '/me/profile/edit';
	return `/me/requests/new?kind=${r.kind}&from=${r.id}`;
}
