# HAILY web

Vue 3 + [frappe-ui](https://ui.frappe.io/) (Vite SPA, TypeScript) for laptop admin, mobile web, and the APK.

```bash
npm install
npm run dev         # http://localhost:5173, proxies /api to the server on :8080
npm run check       # type check (vue-tsc)
npm test            # unit tests (node) + component tests (Chromium via Playwright)
npm run build       # output in build/, embedded into the Rust binary
npm run build:demo  # read-only demo with recorded data, output in build-demo/
npm run smoke       # every route opens cleanly on the demo build (after build:demo)
npm run visual      # screenshots of the main screens (after build:demo)
```

Tests need Chromium: `npx playwright install chromium`, or point `CHROMIUM_PATH` at an installed one.

- Pages: `src/pages/`, listed by URL in `src/router.ts`. Shells and the page header: `src/lib/shell/`.
- Components: frappe-ui (`import { Button } from 'frappe-ui'`) plus HAILY's own in
  `src/lib/components/` — gallery at `/dev/components`.
- Colors: only frappe-ui tokens (`text-ink-*`, `bg-surface-*`, `border-outline-*`); a test fails on raw colors.
- Text: `src/lib/i18n/id.json` (default) and `en.json`, screen strings in `id/<area>.json` /
  `en/<area>.json` — same keys in both (tested).
- Imports use `#lib/...` with explicit `.js` extension, e.g. `import { t } from '#lib/i18n/index.js'`.
