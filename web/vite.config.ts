import { defineConfig } from 'vitest/config';
import { playwright } from '@vitest/browser-playwright';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { fileURLToPath } from 'node:url';

// Component tests run in a real Chromium. Set CHROMIUM_PATH to use a browser
// that is already installed instead of the one `playwright install` downloads.
const chromiumPath = process.env.CHROMIUM_PATH;

// HAILY_DEMO=/Haily builds the read-only demo for GitHub Pages: recorded dummy data
// instead of a server, served from that sub-path with hash routing (see src/lib/demo).
// Hash routing refuses page options, so the demo build runs without src/routes/+layout.ts
// (.github/workflows/pages.yml deletes it first).
const demoBase = process.env.HAILY_DEMO as `/${string}` | undefined;
// App code uses goto('/path') and page.url.pathname; under hash routing those live in the hash.
const appSrc = fileURLToPath(new URL('./src/', import.meta.url));
const demoWrappers: Record<string, string> = {
	navigation: fileURLToPath(new URL('./src/lib/demo/navigation.ts', import.meta.url)),
	state: fileURLToPath(new URL('./src/lib/demo/state.ts', import.meta.url))
};

export default defineConfig({
	define: { __HAILY_DEMO__: JSON.stringify(!!demoBase) },
	plugins: [
		!!demoBase && {
			name: 'haily-demo-routing',
			enforce: 'pre',
			resolveId(source: string, importer?: string) {
				// Kit's `$app` alias may already have turned the specifier into a path.
				const name = /(?:^\$app|\/runtime\/app)\/(navigation|state)$/.exec(source)?.[1];
				if (name && importer?.startsWith(appSrc) && !importer.startsWith(`${appSrc}lib/demo/`)) return demoWrappers[name];
			}
		},
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			// SPA: every route falls back to index.html, served by the Rust server.
			adapter: adapter({ fallback: 'index.html', strict: true, ...(demoBase && { pages: 'build-demo', assets: 'build-demo' }) }),
			...(demoBase && { paths: { base: demoBase }, router: { type: 'hash' as const } })
		})
	],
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
						provider: playwright(
							chromiumPath ? { launchOptions: { executablePath: chromiumPath } } : {}
						),
						instances: [{ browser: 'chromium', headless: true }]
					},
					include: ['src/**/*.svelte.{test,spec}.{js,ts}'],
					exclude: ['src/lib/server/**']
				}
			},
			{
				extends: './vite.config.ts',
				test: {
					name: 'server',
					environment: 'node',
					include: ['src/**/*.{test,spec}.{js,ts}'],
					exclude: ['src/**/*.svelte.{test,spec}.{js,ts}']
				}
			}
		]
	}
});
