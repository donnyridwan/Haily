/** Payroll API shapes (server/src/routes/payroll.rs). Money is integer Rupiah. */

export type Line = { label: string; amount: number };

export type Period = {
	id: number;
	year: number;
	month: number;
	status: 'draft' | 'published';
	published_at: string | null;
	published_by_name: string | null;
	reopened_at: string | null;
	reopened_by_name: string | null;
};

export type PeriodRow = { period: Period; filled: number; employees: number; total_take_home: number };
export type PeriodList = { rows: PeriodRow[]; next: { year: number; month: number } };

export type Item = {
	employee_id: number;
	base_salary: number;
	allowances: Line[];
	deductions: Line[];
	take_home: number;
	note: string;
	updated_at: string;
};

export type AttendanceCounts = {
	present: number;
	late: number;
	absent: number;
	alfa: number;
	leave: number;
	permit: number;
	sick: number;
	off: number;
	missing_out: number;
	late_minutes: number;
	scheduled: number;
};

/** Reference notes: information only, they never change amounts. */
export type Notes = { attendance: AttendanceCounts; overtime_minutes: number; unpaid_reimbursement: number };

export type DetailRow = {
	employee_id: number;
	name: string;
	position: string;
	has_photo: boolean;
	active: boolean;
	item: Item | null;
	notes: Notes;
};

export type PeriodDetail = {
	period: Period;
	rows: DetailRow[];
	totals: { base_salary: number; allowances: number; deductions: number; take_home: number; unfilled: number };
};

export type Slip = {
	period: Period;
	item: Item;
	employee: { name: string; position: string; employee_no: string | null; location_name: string };
	business_name: string;
};

export type MySlip = {
	period_id: number;
	year: number;
	month: number;
	take_home: number;
	published_at: string | null;
	corrected: boolean;
};
