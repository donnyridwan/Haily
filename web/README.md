# HAILY web

SvelteKit (SPA, `adapter-static`) for laptop admin, mobile web, and the APK.

```bash
npm install
npm run dev       # http://localhost:5173, proxies /api to the server on :8080
npm run check     # type check
npm test          # unit tests (node) + component tests (Chromium via Playwright)
npm run build     # output in build/, embedded into the Rust binary
```

Component tests need Chromium: `npx playwright install chromium`, or point
`CHROMIUM_PATH` at an installed one.

- Design tokens: `src/lib/theme/tokens.css` is a copy of `docs/design/tokens.css`
  (a test keeps them identical). Components use only these variables.
- Text: `src/lib/i18n/id.json` (default) and `en.json` — same keys in both (tested).
- Base components: `src/lib/components/` — gallery at `/dev/components`.
- Imports use `#lib/...` with explicit `.js` extension (SvelteKit 3 subpath imports),
  e.g. `import { t } from '#lib/i18n/index.svelte.js'`.
