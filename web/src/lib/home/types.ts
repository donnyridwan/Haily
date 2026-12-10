/** API shapes used by the admin home (attendance daily, requests inbox, contracts). */
export type DailyRow = {
	employee_id: number;
	name: string;
	location_id: number;
	location_name: string;
	status: string;
	flagged: boolean;
	missing_out: boolean;
	attention: boolean;
	plan: { kind: string; shift_name: string | null; schedule: { start_min: number; end_min: number } | null };
	record: { in_at: string | null; in_flags: string; out_flags: string } | null;
};

export type Daily = {
	date: string;
	today: string;
	summary: { total: number; clocked_in: number; late: number; not_in: number; missing_out_yesterday: number; flagged: number };
	rows: DailyRow[];
};

export type RequestRow = {
	id: number;
	employee_id: number;
	employee_name: string;
	has_photo: boolean;
	kind: 'leave' | 'permit' | 'overtime' | 'reimbursement';
	leave_type_code: string | null;
	leave_type_name: string | null;
	leave_category: string | null;
	category_code: string | null;
	category_name: string | null;
	start_date: string;
	end_date: string;
	start_min: number | null;
	end_min: number | null;
	amount: number | null;
	reason: string;
	created_at: string;
};

export type Inbox = { rows: RequestRow[]; pending: Record<string, number> };

export type Expiring = { employee_id: number; name: string; position: string; contract_end: string };

import type { IconName } from '#lib/components/index.js';

export type Stat = { label: string; value: string; total?: string; caption: string; icon: IconName; tone: 'green' | 'yellow' | 'red' | 'gray' };
export type Action = { key: string; icon: IconName; title: string; sub: string; count: string; href: string; phoneOnly?: boolean };
export type Step = { key: string; done: boolean; title: string; sub: string; href?: string };
export type Bar = { date: string; weekday: string; pct: number | null; today: boolean };
export type LocationBar = { id: number; name: string; clockedIn: number; total: number };
