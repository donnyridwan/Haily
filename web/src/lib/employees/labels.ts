/** Words and badge tones for employee data (statuses always come with a word). */
import { ApiError, post } from '#lib/api/client.js';
import type { BadgeTone } from '#lib/components/Badge.svelte';
import { addDays, formatClock, formatDate, isoDate } from '#lib/format.js';
import { i18n, t } from '#lib/i18n/index.svelte.js';
import { session } from '#lib/session.svelte.js';
import { accountState } from './logic.js';
import type { EmployeeRow, LinkCreated } from './types.js';

export function typeLabel(type: string): string {
	return t(`employees.type.${type}`);
}

export function typeTone(type: string): BadgeTone {
	return type === 'contract' ? 'blue' : 'gray';
}

export function docTypeLabel(type: string): string {
	return t(`employees.doc_type.${type}`);
}

export function accountBadge(e: Pick<EmployeeRow, 'active' | 'has_password' | 'is_admin' | 'invite_pending'>): { tone: BadgeTone; label: string } {
	const s = accountState(e);
	const tone: BadgeTone = s === 'invited' ? 'yellow' : s === 'inactive' || s === 'not_invited' ? 'gray' : 'green';
	return { tone, label: t(`employees.account.${s}`) };
}

/** Today in the business time zone. */
export function today(): string {
	return isoDate(new Date(), session.tz);
}

/** Business-time-zone date of an RFC 3339 timestamp. */
export function tsDate(ts: string): string {
	return isoDate(new Date(ts), session.tz);
}

/** `Hari ini, 07.52` / `Kemarin, 08.12` / `3 Des 2026, 07.50`. */
export function formatMoment(ts: string): string {
	const day = tsDate(ts);
	const time = formatClock(ts, session.tz);
	const now = today();
	if (day === now) return t('employees.detail.today_at', { time });
	if (day === addDays(now, -1)) return t('employees.detail.yesterday_at', { time });
	return t('employees.detail.date_at', { date: formatDate(day), time });
}

/** Full link for an API `path` such as `/i/<token>`. */
export function fullUrl(path: string): string {
	return `${location.origin}${path}`;
}

export function createLink(userId: number, kind: 'invite' | 'reset') {
	return post<LinkCreated>(`/users/${userId}/links`, { kind });
}

/** Error code and field from any thrown value. */
export function errorOf(err: unknown): { code: string; field?: string } {
	return err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
}

/** Month name only: `Desember` / `December`. */
export function monthName(month: number): string {
	return new Intl.DateTimeFormat(i18n.locale === 'en' ? 'en-GB' : 'id-ID', { month: 'long', timeZone: 'UTC' }).format(
		new Date(Date.UTC(2000, month - 1, 15))
	);
}
