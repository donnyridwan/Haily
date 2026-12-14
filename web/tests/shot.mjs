// Screenshot of one screen of the demo build (temporary helper for the Vue rebuild).
// usage: node shot.mjs <role> <path> <width> <out.png> [dark]
import { chromium } from 'playwright';
import { readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
const [role, path, width, out, dark] = process.argv.slice(2);
const BUILD = new URL('../build-demo', import.meta.url).pathname, ORIGIN = 'https://demo.test', BASE = '/Haily/';
const b = await chromium.launch({ executablePath: '/opt/pw-browsers/chromium' });
const page = await b.newPage({ viewport: { width: +width, height: 844 }, deviceScaleFactor: 1, colorScheme: dark ? 'dark' : 'light', locale: 'id-ID', timezoneId: 'Asia/Jakarta' });
const errs = [];
page.on('pageerror', (e) => errs.push('pageerror ' + e.message));
page.on('console', (m) => m.type() === 'error' && errs.push('console ' + m.text()));
const recorded = JSON.parse(readFileSync(new URL('../src/lib/demo/fixtures.json', import.meta.url), 'utf8')).recorded;
await page.clock.setFixedTime(new Date(`${recorded}T05:00:00Z`));
await page.addInitScript((r) => localStorage.setItem('haily.demo.role', r), role);
await page.route(`${ORIGIN}/**`, async (route) => {
	const p = new URL(route.request().url()).pathname;
	const file = join(BUILD, p.startsWith(BASE) ? p.slice(BASE.length) : '');
	await route.fulfill({ path: statSync(file, { throwIfNoEntry: false })?.isFile() ? file : join(BUILD, 'index.html') });
});
await page.route((u) => u.origin !== ORIGIN, (r) => r.abort());
await page.goto(`${ORIGIN}${BASE}#${path}`);
await page.waitForLoadState('networkidle');
await page.waitForTimeout(300);
await page.screenshot({ path: out });
console.log(errs.join('\n') || 'no errors');
await b.close();
