import { defineConfig } from '@playwright/test';

// Screenshot regression tests against the read-only demo build (recorded dummy data, no
// server). Build it first: `npm run build:demo`. Update baselines: `npm run visual -- -u`.
export default defineConfig({
	testDir: 'tests/visual',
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
	}
});
