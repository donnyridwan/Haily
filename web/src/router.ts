/**
 * Every URL of the app (they must not change: invite links, notification links and
 * bookmarks point at them). Pages live in `src/pages/<file>.vue` and load on demand; a missing
 * file fails at start-up (and in router.spec.ts).
 */
import { createRouter, createWebHashHistory, createWebHistory, type RouteRecordRaw } from 'vue-router';

const files = import.meta.glob('./pages/**/*.vue');
function page(file: string) {
	const load = files[`./pages/${file}.vue`];
	if (!load) throw new Error(`No page file src/pages/${file}.vue`);
	return load;
}

const r = (path: string, file: string, children?: RouteRecordRaw[]): RouteRecordRaw =>
	children ? { path, component: page(file), children } : { path, component: page(file) };

export const routes: RouteRecordRaw[] = [
	r('/', 'Home'),
	r('/login', 'Login'),
	r('/setup', 'setup/Setup'),
	r('/connect', 'Connect'),
	r('/i/:token', 'Invite'),
	r('/r/:token', 'Reset'),
	r('/dev/components', 'dev/Components'),
	r('/more', 'More'),
	r('/employees', 'employees/List'),
	r('/employees/:id', 'employees/Detail'),
	r('/attendance', 'Attendance'),
	r('/requests', 'Requests'),
	r('/payroll', 'payroll/List'),
	r('/payroll/:id', 'payroll/Detail'),
	r('/announcements', 'Announcements'),
	r('/announcements/surveys/:id', 'announcements/SurveyResults'),
	r('/settings', 'settings/Layout', [
		r('', 'settings/Index'),
		r('business', 'settings/Business'),
		r('locations', 'settings/Locations'),
		r('work-hours', 'settings/WorkHours'),
		r('attendance', 'settings/Attendance'),
		r('leave', 'settings/Leave'),
		r('holidays', 'settings/Holidays'),
		r('admins', 'settings/Admins'),
		r('activity', 'settings/Activity'),
		r('backup', 'settings/Backup')
	]),
	r('/me', 'me/Home'),
	r('/me/clock', 'me/Clock'),
	r('/me/attendance', 'me/attendance/List'),
	r('/me/attendance/:date', 'me/attendance/Day'),
	r('/me/attendance/:date/correct', 'me/attendance/Correct'),
	r('/me/requests', 'me/requests/List'),
	r('/me/requests/new', 'me/requests/New'),
	r('/me/requests/new/sent', 'me/requests/Sent'),
	r('/me/requests/:id', 'me/requests/Detail'),
	r('/me/payslips', 'me/payslips/List'),
	r('/me/payslips/:id', 'me/payslips/Detail'),
	r('/me/info', 'me/info/List'),
	r('/me/info/:id', 'me/info/Detail'),
	r('/me/profile', 'me/profile/Profile'),
	r('/me/profile/edit', 'me/profile/Edit'),
	r('/me/profile/documents', 'me/profile/Documents'),
	r('/me/profile/warnings', 'me/profile/Warnings'),
	r('/me/profile/assets', 'me/profile/Assets'),
	r('/me/policies', 'me/policies/List'),
	r('/me/policies/:id', 'me/policies/Detail'),
	r('/me/surveys/:id', 'me/surveys/Answer'),
	{ path: '/:rest(.*)*', redirect: '/' }
];

export const router = createRouter({
	// The demo (GitHub Pages) has no server fallback, so it routes in the hash.
	history: __HAILY_DEMO__ ? createWebHashHistory(import.meta.env.BASE_URL) : createWebHistory(),
	routes,
	scrollBehavior: (_to, _from, saved) => saved ?? { top: 0 }
});
