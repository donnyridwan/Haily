/** Reference notes ("catatan pendamping") as short text. Information only. */
import { formatDuration } from '#lib/format.js';
import { formatRupiah, t } from '#lib/i18n/index.svelte.js';
import type { Notes, Period } from './types.js';

/** Table/card lines: `8 hadir · 0 telat · 0 alfa` and `Lembur 4 jam · Reimburse Rp120.000` (or `–`). */
export function noteLines(notes: Notes): [string, string] {
	const a = notes.attendance;
	const first = [
		t('payroll.note_present', { n: a.present + a.late }),
		t('payroll.note_late', { n: a.late }),
		t('payroll.note_alfa', { n: a.alfa })
	];
	if (a.sick) first.push(t('payroll.note_sick', { n: a.sick }));
	const second: string[] = [];
	if (notes.overtime_minutes) second.push(t('payroll.note_overtime', { d: formatDuration(notes.overtime_minutes) }));
	if (notes.unpaid_reimbursement) second.push(t('payroll.note_reimburse', { amount: formatRupiah(notes.unpaid_reimbursement) }));
	return [first.join(' · '), second.join(' · ') || '–'];
}

/** Status word and tone for a period. A reopened-then-published period is "corrected". */
export function periodStatus(p: Period): { tone: 'yellow' | 'green' | 'blue'; label: string } {
	if (p.status === 'draft') return { tone: 'yellow', label: t('status.draft') };
	if (p.reopened_at) return { tone: 'blue', label: t('payroll.status_corrected') };
	return { tone: 'green', label: t('status.published') };
}
