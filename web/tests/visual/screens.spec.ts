import { statSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test, type Page } from '@playwright/test';

/*
  Every main screen at laptop (1280) and phone (390) width, light and dark, from the demo build
  with its recorded dummy data. A failing test means the screen changed: look at the diff in the
  HTML report, then either fix the code or accept it with `npm run visual -- -u`.
*/

const BUILD = join(import.meta.dirname, '..', '..', 'build-demo');
// https, or the app shows its "opened without HTTPS" warning.
const ORIGIN = 'https://demo.test';
const BASE = '/Haily/';
// The fixtures were recorded on this day; "x hours ago" and today's attendance depend on it.
const NOW = new Date('2026-12-12T05:00:00Z');

const LAPTOP = { width: 1280, height: 832 };
const PHONE = { width: 390, height: 844 };

type Screen = { name: string; role: 'admin' | 'employee'; path: string; size: typeof LAPTOP; dark?: boolean };

const screens: Screen[] = [
	...[
		['home', '/'],
		['employees', '/employees'],
		['employee-profile', '/employees/1'],
		['attendance', '/attendance'],
		['requests', '/requests'],
		['payroll', '/payroll'],
		['payroll-period', '/payroll/1'],
		['announcements', '/announcements'],
		['settings-business', '/settings'],
		['settings-hours', '/settings/work-hours'],
		['settings-admins', '/settings/admins'],
		['settings-activity', '/settings/activity']
	].map(([name, path]) => ({ name: `laptop-${name}`, role: 'admin' as const, path, size: LAPTOP })),
	...[
		['home', '/'],
		['requests', '/requests'],
		['more', '/more']
	].map(([name, path]) => ({ name: `phone-admin-${name}`, role: 'admin' as const, path, size: PHONE })),
	...[
		['home', '/me'],
		['attendance', '/me/attendance'],
		['requests', '/me/requests'],
		['payslips', '/me/payslips'],
		['profile', '/me/profile']
	].map(([name, path]) => ({ name: `phone-${name}`, role: 'employee' as const, path, size: PHONE }))
];
// Dark theme shares the tokens, so a sample is enough to catch a missing dark value.
const dark = ['laptop-home', 'laptop-payroll-period', 'laptop-requests', 'phone-home', 'phone-admin-home'];
screens.push(...screens.filter((s) => dark.includes(s.name)).map((s) => ({ ...s, name: `${s.name}-dark`, dark: true })));

/** Serve the static demo build without a web server. */
async function serveDemo(page: Page) {
	await page.route(`${ORIGIN}/**`, async (route) => {
		const path = new URL(route.request().url()).pathname;
		const file = join(BUILD, path.startsWith(BASE) ? path.slice(BASE.length) : '');
		await route.fulfill({ path: statSync(file, { throwIfNoEntry: false })?.isFile() ? file : join(BUILD, 'index.html') });
	});
}

for (const s of screens) {
	test(s.name, async ({ page }) => {
		await page.setViewportSize(s.size);
		await page.emulateMedia({ colorScheme: s.dark ? 'dark' : 'light' });
		await page.clock.setFixedTime(NOW);
		await page.addInitScript((role) => localStorage.setItem('haily.demo.role', role), s.role);
		await serveDemo(page);
		await page.goto(`${ORIGIN}${BASE}#${s.path}`);
		await page.waitForLoadState('networkidle');
		await page.evaluate(() => document.fonts.ready);
		// The demo's role switcher floats over the screen; it is not part of the product.
		await expect(page).toHaveScreenshot(`${s.name}.png`, { stylePath: join(import.meta.dirname, 'hide-demo.css') });
	});
}
