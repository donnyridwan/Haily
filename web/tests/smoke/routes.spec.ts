import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import { BASE, NOW, ORIGIN, serveDemo } from '../demo-server.js';

/*
  Every rebuilt screen opens on the demo build at laptop and phone width: no script error,
  nothing wider than the screen, and no English text
  that frappe-ui writes by itself showing up in the Indonesian app.
*/

type Route = { path: string; role: 'admin' | 'employee' };

// One file per area (`routes/<area>.json`: [{ "path": "/me", "role": "employee" }, …]).
const DIR = join(import.meta.dirname, 'routes');
const ROUTES: Route[] = readdirSync(DIR)
	.filter((f) => f.endsWith('.json'))
	.flatMap((f) => JSON.parse(readFileSync(join(DIR, f), 'utf8')) as Route[]);

/** frappe-ui defaults that must be replaced through props/i18n. */
const BANNED = ['Today', 'Now', 'Select time', 'Search shortcuts', 'No results', 'No options', 'Cancel', 'Confirm', 'Close', 'Loading...', 'Select', 'Clear', 'Dismiss', 'Back', '(required)', 'Show password', 'Hide password'];

for (const r of ROUTES) {
	for (const width of [1280, 390]) {
		test(`${r.role} ${r.path} @${width}`, async ({ page }) => {
			const errors: string[] = [];
			page.on('pageerror', (e) => errors.push(e.message));
			page.on('console', (m) => m.type() === 'error' && !/Failed to load resource/.test(m.text()) && errors.push(m.text()));
			await page.setViewportSize({ width, height: 844 });
			await page.clock.setFixedTime(NOW);
			await page.addInitScript((role) => localStorage.setItem('haily.demo.role', role), r.role);
			await serveDemo(page);
			await page.goto(`${ORIGIN}${BASE}#${r.path}`);
			await page.waitForLoadState('networkidle');
			await expect(page.locator('main').first()).toBeVisible();
			const report = await page.evaluate((banned) => {
				const main = document.querySelector('main')!;
				const english: string[] = [];
				const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
				for (let n = walker.nextNode(); n; n = walker.nextNode()) {
					const text = n.textContent?.trim() ?? '';
					if (banned.includes(text)) english.push(text);
				}
				// Screen-reader names and tooltips count too.
				for (const el of document.querySelectorAll('[aria-label], [title]'))
					for (const value of [el.getAttribute('aria-label'), el.getAttribute('title')])
						if (value && banned.some((b) => value === b || value.startsWith(`${b} `) || /^(Close toast|Notifications)/.test(value))) english.push(value);
				return { overflow: main.scrollWidth - main.clientWidth, english };
			}, BANNED);
			expect(errors).toEqual([]);
			expect(report.english).toEqual([]);
			expect(report.overflow).toBeLessThanOrEqual(1);
		});
	}
}

// Android WebView 90–92 lacks Array.prototype.at and Object.hasOwn, which frappe-ui's
// dropdowns call: they must still open there.
test('dropdowns open without Array.prototype.at and Object.hasOwn', async ({ page }) => {
	const errors: string[] = [];
	page.on('pageerror', (e) => errors.push(e.message));
	await page.addInitScript(() => {
		delete (Array.prototype as { at?: unknown }).at;
		delete (Object as { hasOwn?: unknown }).hasOwn;
	});
	await page.setViewportSize({ width: 1280, height: 844 });
	await page.clock.setFixedTime(NOW);
	await page.addInitScript(() => localStorage.setItem('haily.demo.role', 'admin'));
	await serveDemo(page);
	await page.goto(`${ORIGIN}${BASE}#/employees`);
	await page.waitForLoadState('networkidle');
	await page.getByRole('combobox').first().click();
	await expect(page.getByRole('option').first()).toBeVisible();
	expect(errors).toEqual([]);
});

// A notification link to a request that was already decided opens that request.
test('admin opens a decided request from its link', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.clock.setFixedTime(NOW);
	await page.addInitScript(() => localStorage.setItem('haily.demo.role', 'admin'));
	await serveDemo(page);
	await page.goto(`${ORIGIN}${BASE}#/requests?id=7`);
	await page.waitForLoadState('networkidle');
	await page.waitForTimeout(300);
	expect(new URL(page.url()).hash).toBe('#/requests?id=7');
});

// A toast floats over the page; it must not push the app down.
test('a toast does not move the page', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 844 });
	await page.clock.setFixedTime(NOW);
	await page.addInitScript(() => localStorage.setItem('haily.demo.role', 'admin'));
	await serveDemo(page);
	await page.goto(`${ORIGIN}${BASE}#/`);
	await page.waitForLoadState('networkidle');
	const top = () => page.locator('nav[data-slot="sidebar"]').evaluate((el) => el.getBoundingClientRect().top);
	const before = await top();
	await page.locator('main button:has(.lucide-check)').first().click();
	await expect(page.locator('[data-sonner-toast]').first()).toBeVisible();
	expect(await top()).toBe(before);
});
