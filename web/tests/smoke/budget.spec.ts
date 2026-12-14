import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';
import { expect, test } from '@playwright/test';
import { BASE, BUILD, NOW, ORIGIN, serveDemo } from '../demo-server.js';

// Employees open the app on cheap phones: the JavaScript their home screen loads stays small.
const BUDGET_KB = 250;

test('employee home loads at most 250 KB of gzipped JavaScript', async ({ page }) => {
	const scripts = new Set<string>();
	page.on('request', (r) => {
		const path = new URL(r.url()).pathname;
		if (path.endsWith('.js') && path.startsWith(BASE)) scripts.add(path.slice(BASE.length));
	});
	await page.setViewportSize({ width: 390, height: 844 });
	await page.clock.setFixedTime(NOW);
	await page.addInitScript(() => localStorage.setItem('haily.demo.role', 'employee'));
	await serveDemo(page);
	await page.goto(`${ORIGIN}${BASE}#/me`);
	await page.waitForLoadState('networkidle');
	// The demo's recorded data is part of the demo build only, not of the real app.
	const real = [...scripts].filter((f) => !/mock|fixtures|DemoBar/.test(f));
	const kb = real.reduce((sum, f) => sum + gzipSync(readFileSync(join(BUILD, f))).length, 0) / 1024;
	console.log(`employee home: ${real.length} scripts, ${kb.toFixed(0)} KB gzip`);
	expect(kb).toBeLessThanOrEqual(BUDGET_KB);
});
