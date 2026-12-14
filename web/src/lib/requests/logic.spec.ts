import { beforeEach, describe, expect, it } from 'vitest';
import { i18n } from '#lib/i18n/index.js';
import {
	dayWord,
	draftComplete,
	draftFields,
	emptyDraft,
	formBalance,
	leaveTypeLabel,
	overtimeMinutes,
	pendingBalance,
	previewReady,
	requestTitle,
	shortRange,
	signed,
	visualKind,
	correctionSummary,
	profileChanges,
	inboxSummary,
	myRequestMeta,
	againHref
} from './logic.js';
import type { RequestRow } from './types.js';

beforeEach(() => {
	i18n.locale = 'id';
});

describe('overtimeMinutes', () => {
	it('counts across midnight', () => {
		expect(overtimeMinutes(17 * 60, 20 * 60)).toBe(180);
		expect(overtimeMinutes(22 * 60, 2 * 60)).toBe(240);
	});
});

describe('balance display', () => {
	const b = { quota: 12, used: 3, pending: 3, remaining: 9 };
	it('form: free days exclude pending requests', () => {
		expect(formBalance(b, 2)).toEqual({ before: 6, after: 4 });
	});
	it('pending detail adds its own days back', () => {
		expect(pendingBalance(b, 3, 'pending')).toEqual({ before: 9, after: 6 });
		expect(pendingBalance({ quota: 12, used: 10, pending: 5, remaining: 2 }, 5, 'pending')).toEqual({ before: 2, after: -3 });
		expect(pendingBalance(b, 3, 'approved')).toBeNull();
	});
	it('uses a real minus sign', () => {
		expect(signed(-3)).toBe('−3');
		expect(signed(4)).toBe('4');
	});
});

describe('labels', () => {
	const row = {
		kind: 'leave',
		leave_type_code: 'annual',
		leave_type_name: '',
		leave_category: 'leave',
		category_code: null,
		category_name: null,
		start_date: '2026-12-22',
		end_date: '2026-12-24',
		start_min: null,
		end_min: null,
		amount: null
	} as unknown as RequestRow;

	it('names built-in types by code and custom ones by name', () => {
		expect(leaveTypeLabel('annual', '')).toBe('Cuti tahunan');
		expect(leaveTypeLabel('annual', 'Cuti besar')).toBe('Cuti besar');
	});

	it('builds list titles', () => {
		expect(requestTitle(row)).toBe('Cuti tahunan · 22–24 Des');
		expect(requestTitle({ ...row, kind: 'overtime', start_date: '2026-12-09', start_min: 1020, end_min: 1200 })).toBe('Lembur · 9 Des 17.00–20.00');
		expect(requestTitle({ ...row, kind: 'reimbursement', category_code: 'transport', amount: 120000 })).toBe('Reimbursement transportasi · Rp120.000');
		i18n.locale = 'en';
		expect(requestTitle({ ...row, kind: 'reimbursement', category_code: 'transport', amount: 120000 })).toBe('Transport reimbursement · Rp120,000');
	});

	it('short ranges span months', () => {
		expect(shortRange('2026-12-30', '2027-01-02')).toBe('30 Des – 2 Jan');
		expect(shortRange('2026-12-09', '2026-12-09')).toBe('9 Des');
	});

	it('sick permits look different from other permits', () => {
		expect(visualKind({ kind: 'permit', leave_category: 'sick' })).toBe('sick');
		expect(visualKind({ kind: 'permit', leave_category: 'permit' })).toBe('permit');
	});

	it('says today / yesterday in the business time zone', () => {
		const now = new Date('2026-12-10T03:00:00Z'); // 10:00 in Jakarta
		expect(dayWord('2026-12-10T00:30:00Z', 'Asia/Jakarta', now)).toBe('hari ini');
		expect(dayWord('2026-12-09T17:30:00Z', 'Asia/Jakarta', now)).toBe('hari ini'); // 00:30 in Jakarta
		expect(dayWord('2026-12-09T10:00:00Z', 'Asia/Jakarta', now)).toBe('kemarin');
		expect(dayWord('2026-12-01T10:00:00Z', 'Asia/Jakarta', now)).toBe('1 Des');
	});
});

describe('draft', () => {
	it('only sends the fields of its kind', () => {
		const d = { ...emptyDraft('overtime', '2026-12-09'), start_time: '17:00', end_time: '20:00', reason: ' Stok ', leave_type_id: 3 };
		expect(draftFields(d)).toMatchObject({ kind: 'overtime', start_date: '2026-12-09', end_date: null, leave_type_id: null, start_time: '17:00', reason: 'Stok', amount: null });
		expect(draftFields({ ...emptyDraft('leave', '2026-12-09'), leave_type_id: 1 }, { employee_id: 4 })).toMatchObject({ employee_id: 4, leave_type_id: 1, end_date: '2026-12-09' });
	});

	it('knows when it is complete', () => {
		expect(previewReady({ ...emptyDraft('leave', '2026-12-09'), leave_type_id: 1 })).toBe(true);
		expect(previewReady({ ...emptyDraft('leave', '2026-12-09'), leave_type_id: 1, end_date: '2026-12-01' })).toBe(false);
		expect(draftComplete({ ...emptyDraft('overtime', '2026-12-09'), start_time: '17:00', end_time: '20:00' })).toBe(false);
		const r = { ...emptyDraft('reimbursement', '2026-12-09'), category_id: 1, amount: 5000 };
		expect(draftComplete(r)).toBe(true);
		expect(draftComplete(r, { receiptRequired: true })).toBe(false);
	});
});

describe('correction and data-change requests', () => {
	const base = {
		kind: 'correction',
		leave_type_code: null,
		leave_type_name: null,
		leave_category: null,
		category_code: null,
		category_name: null,
		start_date: '2026-12-11',
		end_date: '2026-12-11',
		start_min: 472,
		end_min: 1025,
		amount: null,
		payload: { which: 'out', recorded: { in_min: 472, out_min: null } }
	} as unknown as RequestRow;

	it('titles a correction by its day', () => {
		expect(requestTitle(base)).toBe('Koreksi absen · Jum, 11 Des');
	});

	it('shows recorded and requested times', () => {
		expect(correctionSummary(base)).toEqual({ recorded: 'Masuk 07.52 · Pulang belum absen', requested: 'Pulang 17.05' });
		expect(correctionSummary({ ...base, start_min: 480, payload: { which: 'in', recorded: { in_min: 520, out_min: 1020 } } })).toEqual({
			recorded: 'Masuk 08.40 · Pulang 17.00',
			requested: 'Masuk 08.00'
		});
	});

	it('lists profile changes with field names', () => {
		const row = {
			...base,
			kind: 'profile',
			payload: { changes: { bank_account: { from: '2231', to: '7745' }, address: { from: null, to: 'Jl. Kenanga 4' } } }
		} as unknown as RequestRow;
		expect(profileChanges(row)).toEqual([
			{ field: 'address', label: 'Alamat', from: '–', to: 'Jl. Kenanga 4' },
			{ field: 'bank_account', label: 'Nomor rekening', from: '2231', to: '7745' }
		]);
		expect(requestTitle(row)).toBe('Perubahan data · alamat & nomor rekening');
	});
});

describe('list lines', () => {
	const row = {
		id: 5,
		kind: 'leave',
		status: 'pending',
		employee_name: 'Rina Wulandari',
		reason: 'Liburan',
		attachment_name: null,
		over_quota: false,
		on_behalf: false,
		decided_by_name: 'Budi',
		decision_note: null,
		paid_at: null,
		days: 3,
		start_date: '2026-12-22',
		end_date: '2026-12-24',
		start_min: null,
		end_min: null,
		created_at: '2026-12-10T01:00:00Z'
	} as unknown as RequestRow;
	const now = new Date('2026-12-10T03:00:00Z');

	it('inbox: pending rows show the reason, over-quota rows warn', () => {
		expect(inboxSummary(row)).toEqual({ text: 'Liburan' });
		expect(inboxSummary({ ...row, kind: 'reimbursement', attachment_name: 'nota.jpg' })).toEqual({ text: 'Liburan · Ada foto nota' });
		expect(inboxSummary({ ...row, over_quota: true })).toEqual({ text: 'Melebihi sisa cuti.', warn: true });
	});

	it('inbox: decided rows say who decided', () => {
		expect(inboxSummary({ ...row, status: 'approved' }).text).toBe('Disetujui Budi');
		expect(inboxSummary({ ...row, status: 'approved', kind: 'reimbursement' }).text).toBe('Disetujui Budi · belum dibayar');
		expect(inboxSummary({ ...row, status: 'rejected', decision_note: 'Stok opname' }).text).toBe('Ditolak: Stok opname');
		expect(inboxSummary({ ...row, status: 'cancelled' }).text).toBe('Dibatalkan oleh Rina');
		expect(inboxSummary({ ...row, status: 'approved', on_behalf: true }).text).toBe('Dibuat Budi atas nama Rina');
	});

	it('my list: days and when, or what happened', () => {
		expect(myRequestMeta(row, 'Asia/Jakarta', now)).toBe('3 hari · diajukan hari ini');
		expect(myRequestMeta({ ...row, status: 'rejected', decision_note: 'Stok opname' }, 'Asia/Jakarta', now)).toBe('Stok opname');
		expect(myRequestMeta({ ...row, status: 'cancelled' }, 'Asia/Jakarta', now)).toBe('Dibatalkan sendiri');
		expect(myRequestMeta({ ...row, kind: 'reimbursement', status: 'approved', paid_at: '2026-12-11T00:00:00Z' }, 'Asia/Jakarta', now)).toBe('22 Des · dibayar');
	});

	it('request again opens the matching form', () => {
		expect(againHref(row)).toBe('/me/requests/new?kind=leave&from=5');
		expect(againHref({ ...row, kind: 'correction' })).toBe('/me/attendance/2026-12-22/correct');
		expect(againHref({ ...row, kind: 'profile' })).toBe('/me/profile/edit');
	});
});
