import { describe, expect, it } from 'vitest';
import { isEmployeeArea, isPublic, redirectFor, type GuardState } from './guard.js';

const base: GuardState = { loaded: true, isApp: false, hasServer: true, needsSetup: false, user: null, isPersonal: false };
const admin = { is_admin: true, employee_id: null };
const employee = { is_admin: false, employee_id: 3 };

describe('redirectFor', () => {
	it('waits for the session', () => {
		expect(redirectFor({ ...base, loaded: false }, '/employees')).toBeNull();
	});
	it('sends the app to connect until it knows its server', () => {
		const s = { ...base, isApp: true, hasServer: false };
		expect(redirectFor(s, '/me')).toBe('/connect');
		expect(redirectFor(s, '/i/abc')).toBeNull();
		expect(redirectFor(s, '/r/abc')).toBeNull();
		expect(redirectFor(s, '/connect')).toBeNull();
	});
	it('sends everyone to setup first', () => {
		expect(redirectFor({ ...base, needsSetup: true }, '/login')).toBe('/setup');
		expect(redirectFor({ ...base, needsSetup: true }, '/setup')).toBeNull();
	});
	it('signed out: public pages stay, others go to login', () => {
		expect(redirectFor(base, '/employees')).toBe('/login');
		expect(redirectFor(base, '/me/requests/12')).toBe('/login');
		expect(redirectFor(base, '/login')).toBeNull();
		expect(redirectFor(base, '/i/abc')).toBeNull();
		expect(redirectFor(base, '/setup')).toBe('/login');
	});
	it('signed in: login goes home', () => {
		expect(redirectFor({ ...base, user: admin }, '/login')).toBe('/');
		expect(redirectFor({ ...base, user: { is_admin: true, employee_id: 2 }, isPersonal: true }, '/login')).toBe('/me');
		expect(redirectFor({ ...base, user: employee }, '/login')).toBe('/me');
	});
	it('keeps employees in their area and admins without an employee record out of it', () => {
		expect(redirectFor({ ...base, user: employee }, '/payroll')).toBe('/me');
		expect(redirectFor({ ...base, user: employee }, '/me/requests/12')).toBeNull();
		expect(redirectFor({ ...base, user: admin }, '/me/clock')).toBe('/');
		expect(redirectFor({ ...base, user: admin }, '/payroll')).toBeNull();
	});
});

describe('areas', () => {
	it('knows public and employee paths', () => {
		expect(isPublic('/login')).toBe(true);
		expect(isPublic('/dev/components')).toBe(true);
		expect(isPublic('/me')).toBe(false);
		expect(isEmployeeArea('/me')).toBe(true);
		expect(isEmployeeArea('/me/clock')).toBe(true);
		expect(isEmployeeArea('/messages')).toBe(false);
	});
});
