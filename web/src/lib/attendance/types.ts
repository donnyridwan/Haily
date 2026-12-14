/** Shapes of the attendance, schedule and shift API responses (server/src/routes/attendance.rs, schedule.rs). */

export type Schedule = { start_min: number; end_min: number };

/** What an employee is planned to work on a day. */
export type Plan = {
	kind: 'default' | 'shift' | 'off' | 'holiday';
	shift_id: number | null;
	shift_name: string | null;
	schedule: Schedule | null;
	/** Name of the observed holiday when `kind` is `holiday`. */
	holiday?: string | null;
};

export type AttendanceRecord = {
	id: number;
	employee_id: number;
	work_date: string;
	shift_id: number | null;
	sched_start_min: number | null;
	sched_end_min: number | null;
	in_at: string | null;
	in_lat: number | null;
	in_lng: number | null;
	in_accuracy_m: number | null;
	in_distance_m: number | null;
	in_flags: string;
	out_at: string | null;
	out_lat: number | null;
	out_lng: number | null;
	out_accuracy_m: number | null;
	out_distance_m: number | null;
	out_flags: string;
	late_minutes: number;
	early_minutes: number;
	unexcused: boolean;
	corrected: boolean;
	has_in_photo: boolean;
	has_out_photo: boolean;
	in_note: string | null;
	out_note: string | null;
};

/** Server DayStatus values (rules/attendance.rs). */
export type DayStatus = 'present' | 'late' | 'absent' | 'alfa' | 'leave' | 'permit' | 'sick' | 'off' | 'not_yet' | 'upcoming';

export type MyLocation = { id: number; name: string; address: string; lat: number | null; lng: number | null; radius_m: number };

export type Today = {
	server_time: string;
	timezone: string;
	work_date: string;
	plan: Plan;
	record: AttendanceRecord | null;
	status: DayStatus;
	next_action: 'in' | 'out' | 'done';
	location: MyLocation;
	rules: {
		require_selfie: boolean;
		validate_location: boolean;
		gps_accuracy_m: number;
		grace_minutes: number;
		photo_retention_days?: number;
	};
	yesterday_missing_out: boolean;
};

export type ClockResult = { record: AttendanceRecord; flags: string[]; distance_m: number | null };

export type Counts = {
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
	overtime_minutes: number;
};

export type MonthDay = {
	date: string;
	plan: Plan;
	record: AttendanceRecord | null;
	status: DayStatus;
	missing_out: boolean;
	flagged: boolean;
};

export type MonthView = { year: number; month: number; counts: Counts; days: MonthDay[] };

export type DailyRow = {
	employee_id: number;
	name: string;
	position: string;
	has_photo: boolean;
	location_id: number;
	location_name: string;
	plan: Plan;
	record: AttendanceRecord | null;
	status: DayStatus;
	missing_out: boolean;
	flagged: boolean;
	attention: boolean;
	previous: { record: AttendanceRecord; plan: Plan } | null;
};

export type Daily = {
	date: string;
	today: string;
	summary: { total: number; clocked_in: number; late: number; not_in: number; missing_out_yesterday: number; flagged: number };
	rows: DailyRow[];
};

export type MonthlyRow = {
	employee_id: number;
	name: string;
	position: string;
	has_photo: boolean;
	location_name: string;
	counts: Counts;
};

export type Monthly = { year: number; month: number; rows: MonthlyRow[] };

export type RecordDetail = {
	record: AttendanceRecord;
	plan: Plan;
	status: DayStatus;
	missing_out: boolean;
	employee: { name: string; position: string };
	location: { name: string; lat: number | null; lng: number | null; radius_m: number };
	corrections: { id: number; by_name: string | null; reason: string; before: string; after: string; at: string }[];
};

export type Shift = { id: number; name: string; start_min: number; end_min: number; active: boolean };

export type WeekRow = { employee_id: number; name: string; position: string; has_photo: boolean; days: Plan[] };
export type Week = { start: string; dates: string[]; rows: WeekRow[] };
export type MyWeek = { start: string; days: { date: string; plan: Plan }[] };

export type Location = { id: number; name: string; address: string; lat: number | null; lng: number | null; radius_m: number; employee_count: number };
