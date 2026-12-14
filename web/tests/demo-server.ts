import { readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import type { Page } from '@playwright/test';

/** The read-only demo build (`npm run build:demo`), served to the browser without a web server. */
export const BUILD = join(import.meta.dirname, '..', 'build-demo');
// https, or the app shows its "opened without HTTPS" warning.
export const ORIGIN = 'https://demo.test';
export const BASE = '/Haily/';
// Noon in Jakarta on the day the fixtures were recorded; "x hours ago" and today's attendance depend on it.
const recorded: string = JSON.parse(readFileSync(join(import.meta.dirname, '..', 'src', 'lib', 'demo', 'fixtures.json'), 'utf8')).recorded;
export const NOW = new Date(`${recorded}T05:00:00Z`);

export async function serveDemo(page: Page) {
	await page.route(`${ORIGIN}/**`, async (route) => {
		const path = new URL(route.request().url()).pathname;
		const file = join(BUILD, path.startsWith(BASE) ? path.slice(BASE.length) : '');
		await route.fulfill({ path: statSync(file, { throwIfNoEntry: false })?.isFile() ? file : join(BUILD, 'index.html') });
	});
	// Map tiles and other outside hosts are not part of the test.
	await page.route((url) => url.origin !== ORIGIN, (route) => route.abort());
}
