# HAILY

Self-hosted HRIS for Indonesian small businesses (UMKM, <100 employees, mostly <50). The owner installs it with Docker on their own machine or VPS; employees clock in with selfie + GPS, request leave, and read payslips from their phone (web or Android APK).

The project owner writes in Indonesian. Reply to them in Indonesian. Code, identifiers, comments, commit messages, and API names are in English.

## Read first
- Product requirements (Indonesian): `docs/prd.md`
- Technical design and build order: `docs/superpowers/specs/2026-12-10-haily-technical-design.md` — this is the source of truth for architecture decisions.
- Design index (ID↔EN terms; the Figma file is history, no longer the reference): `docs/design/README.md`
- UI rebuild on frappe-ui: `docs/superpowers/specs/2026-12-14-haily-frappe-ui-design.md`

## Stack (decided — don't swap without asking)
- `server/`: Rust, Axum, sqlx with SQLite (WAL), tokio. Single binary that also serves the built SPA, the mobile live-update bundle, and the APK file.
- `web/`: Vue 3 + vue-router + [frappe-ui](https://ui.frappe.io/) (Tailwind 3 preset), Vite SPA, TypeScript. One codebase for laptop admin, mobile web, and the APK.
- `mobile/`: Capacitor Android shell around the same web build, `@capgo/capacitor-updater` (manual mode, self-hosted: bundles come from each business's own server), small Kotlin plugin for mock-location detection.
- `deploy/`: Dockerfile (multi-arch amd64/arm64), `docker-compose.yml` with `haily` + `cloudflared` (Cloudflare Tunnel), `install.sh`.

## Non-negotiable rules
- Attendance time is always server time. Never trust the phone clock.
- Money is integer Rupiah (`i64`). Timestamps stored in UTC; day boundaries use the business time zone.
- No dependency on email, SMS, push services, or other third parties for core features. Accounts are created by invite links and passwords reset by admin-generated links.
- All UI text goes through i18n (`web/src/lib/i18n/id.json` default, `en.json`). The server returns error codes, not sentences.
- Colors only through frappe-ui semantic tokens (`text-ink-*`, `bg-surface-*`, `border-outline-*`) — no raw colors or palette classes. Support light, dark, and system themes.
- Statuses are always shown with a word, never color alone.
- Payroll is manual by design (no tax/BPJS calculation). "Reference notes" never change amounts.
- Activity log is append-only.
- Selfies come from the live front camera only (no gallery), are downscaled client-side, re-encoded and EXIF-stripped server-side, and auto-deleted after the configured retention (default 90 days).
- Back up the database automatically before running migrations.

## Design fidelity
Screens use frappe-ui components and patterns (Frappe HR / CRM style); Figma is no longer the reference. Laptop reference width is 1280, phone 390 (one breakpoint: Tailwind `md`, 768px). Admin tables become cards on phone; the employee area is a 480px phone column on every screen.

## Conventions (from M0)
- Web imports use subpath imports with explicit extensions: `#lib/i18n/index.js`, `#lib/components/index.js`; Vue files keep `.vue`.
- Component tests run in Chromium (vitest browser mode). In a cloud session set `CHROMIUM_PATH=/opt/pw-browsers/chromium`.
- Pages live in `web/src/pages/` and are listed in `web/src/router.ts` (URLs must not change). Shared state modules are Vue `reactive()` singletons (`session`, `i18n`, `theme`, `app`).
- `lib/theme/colors.spec.ts` fails on raw colors (`#hex`, `rgb()`, `bg-blue-500`, `[#…]`). Use a frappe token class.
- The server adds the sha256 of the SPA's inline bootstrap script to the CSP at startup; restart the server after rebuilding the web app in debug.
- Use frappe-ui components directly; HAILY's own (`Modal`, `StatusBadge`, `MoneyInput`, `Camera`, `MapView`, `Icon`…) live in `web/src/lib/components/`; the gallery is at `/dev/components`. Do not use frappe `DatePicker`/`TimePicker`/`Dialog` (untranslatable English); use `TextInput type="date"` and `Modal`.

## Conventions (from M1–M9)
- i18n: shared strings in `i18n/id.json` / `en.json`; screen strings in `i18n/<lang>/<area>.json`, read as `t('<area>.key')`. Both languages must have the same keys and placeholders (tested).
- Every signed-in screen starts with `#lib/shell/PageHeader.vue` (it renders frappe-ui's desktop or mobile header into the shell).
- Dates/times: `#lib/format.js` (`YYYY-MM-DD` dates, minutes-after-midnight times, RFC 3339 UTC timestamps).
- Android app mode (`#lib/app/native.js`): the web bundle runs from `https://localhost`, calls the business server with a Bearer token (`setApiBase`/`setBearer`); `<img src="/api/v1/...">` GETs are proxied natively, so markup is the same as on the web. Raise `MIN_APK_VERSION` (server `routes/app.rs`) together with `versionCode` (`mobile/android/app/build.gradle`) when the web app needs a native change.
- Server: dynamic SQL goes through `sqlx::AssertSqlSafe`; optional JSON bodies are `JsonBody<T>` with `#[serde(default)]` fields (not `Option<JsonBody>`).
- Load test: `tools/loadtest/clockin.mjs` (see its README); keep p95 < 1 s for 100 clock-ins in 5 min on one core.
- `haily restore <zip>` restores a Settings backup (used by `deploy/install.sh restore`).
- Smoke test (`web/tests/smoke`, run in CI): every route listed in `tests/smoke/routes/*.json` opens on the demo build at 1280 and 390 without script errors, overflow, or frappe-ui English text. Add new routes there.
- Screenshot regression (`web/tests/visual`, run in CI): `npm run build:demo && npm run visual` compares the main screens (demo data, 1280/390, light/dark) with committed baselines. After an intended UI change, update them with `npm run visual -- -u` and look at the new images before committing. Baselines come from CI's Chromium: if only the local browser differs, take the `visual-diff` artifact's actual images.

## How to work
- Follow the build order (M0 → M9) in the technical design. Each milestone should leave the app runnable and testable by a real user.
- Write tests for business rules (lateness/grace period, overnight shifts, leave balance, take-home calculation, permissions) before or alongside the code.
- Keep it light: prefer small, well-maintained, permissively licensed dependencies. Check the resulting Docker image size and idle RAM when adding heavy crates or npm packages.
- Before calling a milestone done: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, web type check and tests all pass.
- Work on a branch per milestone and open a PR into `main`.
