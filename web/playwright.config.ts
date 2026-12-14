import { defineConfig } from '@playwright/test';

// Both suites run against the read-only demo build (recorded dummy data, no server).
// Build it first: `npm run build:demo`.
//  - smoke: every screen opens cleanly (`npm run smoke`).
//  - visual: screenshots of the main screens (`npm run visual`; update with `-- -u`).
export default defineConfig({
	snapshotPathTemplate: '{testDir}/__screenshots__/{arg}{ext}',
	fullyParallel: true,
	reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : 'list',
	expect: {
		// Glyphs outside the bundled Inter subset (→, ⌘) come from system fonts and may differ by a few pixels.
		toHaveScreenshot: { maxDiffPixelRatio: 0.002 }
	},
	use: {
		browserName: 'chromium',
		locale: 'id-ID',
		timezoneId: 'Asia/Jakarta',
		launchOptions: process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {}
	},
	projects: [
		{ name: 'smoke', testDir: 'tests/smoke' },
		{ name: 'visual', testDir: 'tests/visual' }
	]
});
