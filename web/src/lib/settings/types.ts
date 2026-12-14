/** Response shapes of the settings endpoints (server/src/routes/settings.rs, system.rs, info.rs). */
export type { WorkDay } from './logic.js';

export type BusinessSettings = {
	name: string;
	timezone: string;
	locale: string;
	grace_minutes: number;
	gps_accuracy_m: number;
	require_selfie: boolean;
	validate_location: boolean;
	photo_retention_days: number;
	default_leave_days: number;
	update_check: boolean;
	step_location: number;
	step_hours: number;
	step_leave: number;
	step_employees: number;
	logo_url: string | null;
};

export type Location = {
	id: number;
	name: string;
	address: string;
	lat: number | null;
	lng: number | null;
	radius_m: number;
	employee_count: number;
};

export type LocationInput = { name: string; address: string; lat: number | null; lng: number | null; radius_m: number };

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

export type AdminRow = {
	id: number;
	name: string;
	phone: string | null;
	email: string | null;
	is_admin: boolean;
	is_owner: boolean;
	employee_id: number | null;
	position: string | null;
	/** RFC 3339; absent in old demo fixtures. */
	admin_since?: string | null;
};

export type LogRow = {
	id: number;
	at: string;
	actor_id: number | null;
	actor_name: string | null;
	action: string;
	target_type: string | null;
	target_id: number | null;
	target_name: string | null;
	details: Record<string, unknown>;
};

export type Backup = { name: string; size: number; created_at: string };

export type InviteLink = { kind: string; path: string; expires_at: string };

export type Holiday = {
	id: number;
	date: string;
	name: string;
	kind: 'national' | 'collective' | 'business';
	location_id: number | null;
	location_name: string | null;
	observed: boolean;
};
