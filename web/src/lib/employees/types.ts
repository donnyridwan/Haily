/** Shapes returned by the employees API (`server/src/routes/employees.rs`). */

export const EMPLOYMENT_TYPES = ['permanent', 'contract', 'daily', 'intern'] as const;
export type EmploymentType = (typeof EMPLOYMENT_TYPES)[number];

export const DOC_TYPES = ['contract', 'id_card', 'diploma', 'family_card', 'tax_id', 'other'] as const;
export type DocType = (typeof DOC_TYPES)[number];

/** Row of `GET /employees`. */
export type EmployeeRow = {
	id: number;
	user_id: number;
	name: string;
	phone: string | null;
	email: string | null;
	employee_no: string | null;
	position: string;
	location_id: number;
	location_name: string;
	employment_type: string;
	join_date: string;
	active: boolean;
	has_photo: boolean;
	has_password: boolean;
	is_admin: boolean;
	contract_end: string | null;
	invite_pending: boolean;
	active_warning: number | null;
};

/** `GET /employees/{id}`. */
export type EmployeeDetail = Omit<EmployeeRow, 'contract_end' | 'active_warning'> & {
	birth_date: string | null;
	address: string | null;
	emergency_name: string | null;
	emergency_phone: string | null;
	bank_name: string | null;
	bank_account: string | null;
	bank_holder: string | null;
	leave_quota: number | null;
	probation_end: string | null;
	exit_date: string | null;
	exit_reason: 'resigned' | 'contract_end' | 'dismissed' | 'other' | null;
	exit_note: string | null;
	leave_quota_effective: number;
	deactivated_at: string | null;
	deactivation_reason: string | null;
	is_owner: boolean;
};

export type DocumentRow = {
	id: number;
	employee_id: number;
	doc_type: string;
	title: string;
	note: string;
	file_name: string;
	mime: string;
	size: number;
	contract_start: string | null;
	contract_end: string | null;
	created_at: string;
};

export type WarningRow = {
	id: number;
	employee_id: number;
	level: number;
	issued_on: string;
	valid_until: string;
	reason: string;
	file_name: string | null;
	created_at: string;
	active: boolean;
};

/** Invite or reset link (`POST /users/{id}/links`, or `invite` in the create response). */
export type LinkCreated = { kind: 'invite' | 'reset'; path: string; expires_at: string };

export type Location = { id: number; name: string; employee_count: number };

export type Balance = { quota: number; used: number; pending: number; remaining: number };

export type MonthView = {
	year: number;
	month: number;
	counts: { present: number; late: number; alfa: number; absent: number; leave: number };
	days: { date: string; record: { in_at: string | null } | null }[];
};

export type OvertimeRow = { start_date: string; start_min: number | null; end_min: number | null };

export type Asset = {
	id: number;
	employee_id: number;
	name: string;
	note: string;
	handed_on: string;
	returned_on: string | null;
};
