import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import { BASE, NOW, ORIGIN, serveDemo } from '../demo-server.js';

/*
  Every rebuilt screen opens on the demo build at laptop and phone width: no script error,
  a real page (not the placeholder), nothing wider than the screen, and no English text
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
			await expect(page.locator('[data-pending]')).toHaveCount(0);
			const report = await page.evaluate((banned) => {
				const main = document.querySelector('main')!;
				const english: string[] = [];
				const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
				for (let n = walker.nextNode(); n; n = walker.nextNode()) {
					const text = n.textContent?.trim() ?? '';
					if (banned.includes(text)) english.push(text);
				}
				return { overflow: main.scrollWidth - main.clientWidth, english };
			}, BANNED);
			expect(errors).toEqual([]);
			expect(report.english).toEqual([]);
			expect(report.overflow).toBeLessThanOrEqual(1);
		});
	}
}
