import { defineConfig } from 'vitest/config';
import { fileURLToPath } from 'node:url';
import vue from '@vitejs/plugin-vue';
import { playwright } from '@vitest/browser-playwright';

// Component tests run in a real Chromium. Set CHROMIUM_PATH to use a browser
// that is already installed instead of the one `playwright install` downloads.
const chromiumPath = process.env.CHROMIUM_PATH;

// HAILY_DEMO=/Haily builds the read-only demo for GitHub Pages: recorded dummy data
// instead of a server, served from that sub-path with hash routing (see src/lib/demo).
const demoBase = process.env.HAILY_DEMO;

export default defineConfig({
	base: demoBase ? `${demoBase}/` : '/',
	define: { __HAILY_DEMO__: JSON.stringify(!!demoBase) },
	plugins: [
		{
			// frappe-ui parts with English screen-reader text: use translated copies.
			name: 'haily-translated-parts',
			enforce: 'pre',
			resolveId(source, importer) {
				const part = /\/(RequiredIndicator|ToastProvider)\.vue$/.exec(source)?.[1];
				if (part && importer?.includes('frappe-ui'))
					return fileURLToPath(new URL(`./src/lib/components/${part}.vue`, import.meta.url));
			}
		},
		vue()
	],
	publicDir: 'static',
	// Found only through ToastProvider's swap; listing it stops a mid-run reload in browser tests.
	optimizeDeps: { include: ['vue-sonner'] },
	build: {
		outDir: demoBase ? 'build-demo' : 'build',
		emptyOutDir: true,
		// The Rust server caches `_app/immutable/` for a year (server/src/spa.rs).
		assetsDir: '_app/immutable',
		target: 'chrome90'
	},
	server: {
		// `npm run dev` talks to `cargo run` for the API.
		proxy: { '/api': process.env.HAILY_API ?? 'http://127.0.0.1:8080' }
	},
	test: {
		expect: { requireAssertions: true },
		projects: [
			{
				extends: './vite.config.ts',
				test: {
					name: 'client',
					browser: {
						enabled: true,
						provider: playwright(chromiumPath ? { launchOptions: { executablePath: chromiumPath } } : {}),
						instances: [{ browser: 'chromium', headless: true }]
					},
					include: ['src/**/*.browser.spec.ts']
				}
			},
			{
				extends: './vite.config.ts',
				test: {
					name: 'server',
					environment: 'node',
					include: ['src/**/*.spec.ts'],
					exclude: ['src/**/*.browser.spec.ts']
				}
			}
		]
	}
});
