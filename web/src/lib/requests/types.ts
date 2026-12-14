/** API shapes for requests (see server/src/routes/requests.rs). */

/** Kinds an employee picks in the request form. */
export type FormKind = 'leave' | 'permit' | 'overtime' | 'reimbursement';
export const KINDS: FormKind[] = ['leave', 'permit', 'overtime', 'reimbursement'];
/** All kinds in the inbox: corrections and data changes start from their own screens. */
export type Kind = FormKind | 'correction' | 'profile';

/** Employee data an employee may ask to change (server: requests.rs PROFILE_FIELDS). */
export const PROFILE_FIELDS = ['phone', 'address', 'emergency_name', 'emergency_phone', 'bank_name', 'bank_account', 'bank_holder'] as const;
export type ProfileField = (typeof PROFILE_FIELDS)[number];
export type CorrectionPayload = { which: 'in' | 'out'; recorded: { in_min: number | null; out_min: number | null } };
export type ProfilePayload = { changes: Partial<Record<ProfileField, { from: string | null; to: string | null }>> };

export type Balance = { quota: number; used: number; pending: number; remaining: number };

export type RequestRow = {
	id: number;
	employee_id: number;
	employee_name: string;
	position: string;
	has_photo: boolean;
	kind: Kind;
	status: 'pending' | 'approved' | 'rejected' | 'cancelled';
	leave_type_id: number | null;
	leave_type_code: string | null;
	leave_type_name: string | null;
	/** leave | permit | sick */
	leave_category: string | null;
	start_date: string;
	end_date: string;
	days: number;
	start_min: number | null;
	end_min: number | null;
	amount: number | null;
	category_id: number | null;
	category_code: string | null;
	category_name: string | null;
	reason: string;
	attachment_name: string | null;
	over_quota: boolean;
	on_behalf: boolean;
	decided_by_name: string | null;
	decided_at: string | null;
	decision_note: string | null;
	paid_at: string | null;
	created_at: string;
	payload: CorrectionPayload | ProfilePayload | null;
};

export type Planned = { kind: string; shift_id: number | null; shift_name: string | null; schedule: { start_min: number; end_min: number } | null; holiday?: string | null };

export type RequestDetail = RequestRow & {
	balance?: Balance;
	overlapping?: { id: number; name: string; start_date: string; end_date: string; status: string }[];
	affected?: { date: string; plan: Planned }[];
};

export type Inbox = { rows: RequestRow[]; pending: Partial<Record<Kind, number>>; unpaid_reimbursements: number };

export type LeaveType = {
	id: number;
	code: string | null;
	name: string;
	category: 'leave' | 'permit' | 'sick';
	deducts_quota: boolean;
	needs_attachment: boolean;
	active: boolean;
};

export type Category = { id: number; code: string | null; name: string; active: boolean };

export type Preview = { days: number; over_quota: boolean; balance: Balance | null };

/** What the request form holds before it is sent. */
export type Draft = {
	kind: FormKind;
	leave_type_id: number | null;
	start_date: string;
	end_date: string;
	/** `HH:MM` from `<input type="time">`. */
	start_time: string;
	end_time: string;
	amount: number;
	category_id: number | null;
	reason: string;
	file: File | null;
};

/** Employee choice in the admin's "create on behalf" dialog. */
export type PickEmployee = { id: number; name: string; position: string; active: boolean };
