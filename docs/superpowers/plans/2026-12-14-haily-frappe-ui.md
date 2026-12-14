# HAILY Frappe UI Rebuild Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the SvelteKit web app in `web/` with a Vue 3 + frappe-ui app that has every screen, field and flow of commit `ab9c663`.

**Architecture:** Vite SPA with Vue 3 (`<script setup lang="ts">`), vue-router 4 (explicit route table, lazy pages), Tailwind 3.4 with the `frappe-ui/tailwind` preset. Framework-free TS (API client, formatting, per-area logic, i18n catalogs, demo mock) is carried over; Svelte rune state classes become Vue `reactive()` singletons. The old Svelte sources move to `web/legacy/` in Task 1 and leave it area by area as each is rewritten; `web/legacy/` is deleted in the last task.

**Tech Stack:** Vue 3.5, vue-router 4, frappe-ui 1.3, Tailwind 3.4, PostCSS (`@csstools/postcss-oklab-function`), dayjs locales, Vitest 5 browser mode (Chromium) + `vitest-browser-vue`, vue-tsc, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-14-haily-frappe-ui-design.md` (owner: no Figma work at all; go straight to work).

## Global Constraints

- Feature reference: commit `ab9c663`. Read old code with `git show ab9c663:web/src/<path>` or from `web/legacy/`.
- Every visible string through `t()`; `id` and `en` catalogs have the same keys and placeholders (existing `i18n.spec.ts`). New strings go into `web/src/lib/i18n/{id,en}/<area>.json`.
- Statuses always shown with a word (frappe `Badge` with `label`, never colour alone).
- No raw colours in `web/src` (`#hex`, `rgb(`, `hsl(`, `oklch(`, arbitrary `[#...]` classes, palette classes such as `bg-blue-500`); only frappe semantic token classes (`surface-*`, `ink-*`, `outline-*`) or their CSS variables.
- Imports use `#lib/...` with explicit `.js` extension for TS modules (`.vue` files keep `.vue`).
- URLs stay exactly as today (list in Task 1 router table). Laptop reference 1280, phone 390. Admin screens work on phones (cards + admin bottom tabs); `/me` is a 480px column on laptops.
- Build output: `web/build` (assets under `_app/immutable/` so `server/src/spa.rs` caching and rust-embed stay unchanged); demo: `HAILY_DEMO=/Haily` → `web/build-demo`, hash history.
- No inline `<script>` in `index.html` (CSP); `static/theme-init.js` stays a file.
- APK: keep `#lib/app/native` behaviour (`notifyAppReady`, Bearer, `setApiBase`, native image proxy); `MIN_APK_VERSION` unchanged.
- Employee home first-load JS ≤ 250 KB gzip. Minimum browser: Chrome/Android WebView 90.
- Frappe data layer (`useCall`, `createResource`…) not used; API through `#lib/api/client.js`.
- Before each commit: `npm run check` (vue-tsc), `npm test`, `npm run build`. Push to `claude/loving-euler-fx44wj` only; `main` gets the work once, at the end.

## Review Focus

1. Signed-out or expired session on a deep link (`/me/requests/12` after reload) → login, then back to a working screen; covered by `guard.spec.ts` (Task 1).
2. Admin using a phone (390 wide) on every admin route → usable cards and bottom tabs, no horizontal scroll; covered by the smoke spec at 390 (each page task).
3. English default text from frappe-ui (`Today`, `Select time`, `No results`, `Cancel`…) in an Indonesian screen; covered by the smoke spec's banned-strings check (Task 1, applied to every route).
4. Old WebView (Chrome 90) gets no colours from `oklch()`; covered by `css-fallback.spec.ts` (Task 1).
5. An installed APK receiving the Vue bundle must still report ready, or it rolls back; covered by `native.spec.ts` (Task 1).

---

### Task 1: Foundation

**Files:**
- Move: all of `web/src/routes/**`, every `*.svelte` and `*.svelte.ts` under `web/src/lib/**`, `web/src/lib/theme/{base.css,ui.css,tokens.css,classes.spec.ts}`, `web/src/lib/settings/settings.css`, `web/src/app.html`, `web/src/hooks.client.ts`, `web/src/app.d.ts` → `web/legacy/` (same relative paths). Delete `docs/design/tokens.css`, `web/src/lib/theme/theme.spec.ts`'s tokens-identical case.
- Keep in place (framework-free): `lib/api/client.ts`, `lib/format.ts`, `lib/*/{logic,types,labels,when,week,daily,clock,stats,money,notes,request,names,sections,status,nav,icons}.ts` and their `*.spec.ts`, `lib/i18n/**/*.json`, `lib/demo/fixtures.json`.
- Create: `web/index.html`, `web/vite.config.ts` (rewrite), `web/tailwind.config.js`, `web/postcss.config.js`, `web/tsconfig.json` (rewrite), `web/src/main.ts`, `web/src/App.vue`, `web/src/router.ts`, `web/src/env.d.ts`, `web/src/style.css`.
- Port to `.ts` with Vue `reactive()`: `lib/i18n/index.ts`, `lib/theme/theme.ts`, `lib/session.ts`, `lib/app/native.ts`, `lib/components/toast.ts` (wraps frappe `toast`), `lib/shell/counts.ts`, `lib/shell/notifications.ts`, `lib/attendance/server-clock.ts`, `lib/demo/mock.ts` (mount `DemoBar.vue` with `createApp`).
- Create: `lib/guard.ts`, `lib/guard.spec.ts`, `lib/theme/colors.spec.ts`, `tests/smoke/routes.spec.ts`, `tests/smoke/css-fallback.spec.ts`, `playwright.config.ts` (two projects: `visual`, `smoke`).

**Interfaces:**
- Produces:
  - `redirectFor(s: { loaded: boolean; isApp: boolean; hasServer: boolean; needsSetup: boolean; user: { is_admin: boolean; employee_id: number | null } | null; isPersonal: boolean }, path: string): string | null` in `lib/guard.ts` (the rules of `legacy/routes/+layout.svelte`, unchanged).
  - `isPublic(path: string): boolean`, `isEmployeeArea(path: string): boolean` in `lib/guard.ts`.
  - `t(key, params?)`, `tError(code)`, `i18n.locale`, `i18n.set(locale)`, `formatRupiah/formatTime/formatDateLong` — same names as today, from `#lib/i18n/index.js`.
  - `theme.preference`, `theme.resolved`, `theme.set(pref)` from `#lib/theme/theme.js`; `session` (same fields/methods) from `#lib/session.js`; `app`, `isApp()` from `#lib/app/native.js`; `toast.show(text, tone)` from `#lib/components/toast.js`.
  - `router.ts`: `routes: RouteRecordRaw[]` holding every URL below, each with `meta: { title?: string }` and a lazy `component`; unported URLs point to `pages/Pending.vue` (shows `t('common.loading')`-style "coming" text) until their task replaces them.
    URLs: `/`, `/login`, `/setup`, `/connect`, `/i/:token`, `/r/:token`, `/dev/components`, `/more`, `/employees`, `/employees/:id`, `/attendance`, `/requests`, `/payroll`, `/payroll/:id`, `/announcements`, `/announcements/surveys/:id`, `/settings` + children `business|locations|work-hours|attendance|leave|holidays|admins|activity|backup`, `/me`, `/me/clock`, `/me/attendance`, `/me/attendance/:date`, `/me/attendance/:date/correct`, `/me/requests`, `/me/requests/new`, `/me/requests/new/sent`, `/me/requests/:id`, `/me/payslips`, `/me/payslips/:id`, `/me/info`, `/me/info/:id`, `/me/profile`, `/me/profile/edit`, `/me/profile/documents`, `/me/profile/warnings`, `/me/profile/assets`, `/me/policies`, `/me/policies/:id`, `/me/surveys/:id`, catch-all → `/`.
  - `App.vue`: `FrappeUIProvider`, applies `theme.resolved` to `<html data-theme>`, `i18n.locale` to `<html lang>` and dayjs locale, runs `redirectFor` in `router.beforeEach`, renders `AdminShell`/`EmployeeShell`/bare by `isPublic`/`isEmployeeArea` (shells from Task 2; Task 1 renders `<RouterView>` bare), shows the APK-outdated bar.
  - `tests/smoke/routes.spec.ts`: `const ROUTES: { path: string; role: 'admin' | 'employee' }[]` — each page task appends its paths. For each route × width 1280/390 on the demo build: no `pageerror`, no console error, `main` visible, no element wider than the viewport, and none of `BANNED = ['Today', 'Select time', 'Search shortcuts', 'No results', 'Cancel', 'Confirm', 'Loading...', 'Select', 'Clear']` as a whole text node.

- [ ] **Step 1: Write failing tests** — `guard.spec.ts` cases: not loaded → null; app without server on `/me` → `/connect`, on `/i/x` → null; needs setup → `/setup`; no user on `/employees` → `/login`, on `/login` → null; admin (not personal) on `/login` → `/`; employee on `/login` → `/me`; employee on `/payroll` → `/me`; admin without `employee_id` on `/me/clock` → `/`. `colors.spec.ts`: scans `src/**/*.{vue,ts,css}` (excluding `*.json`, `*.spec.ts`) with the banned patterns from Global Constraints and lists offenders. `css-fallback.spec.ts`: after `npm run build`, every `oklch(` declaration in `build/_app/immutable/**/*.css` is preceded in the same rule by a declaration of the same property without `oklch(`. `native.spec.ts`: add case "app start calls CapacitorUpdater.notifyAppReady once" with the plugin mocked on `window.Capacitor`.
- [ ] **Step 2: Run** `npm test` → Expected: FAIL (`lib/guard.ts` missing; native start not wired).
- [ ] **Step 3: Implement** the toolchain (deps: add `vue`, `vue-router`, `frappe-ui`, `tailwindcss@^3.4`, `postcss`, `autoprefixer`, `@csstools/postcss-oklab-function`, `dayjs`, `@vitejs/plugin-vue`, `vue-tsc`, `vitest-browser-vue`; remove all `svelte*`, `@sveltejs/*`, `@lucide/svelte`, `@fontsource/inter`), `build.outDir` `build`, `build.assetsDir` `_app/immutable`, `base` `/Haily/` + `outDir build-demo` + `define __HAILY_DEMO__` when `HAILY_DEMO` is set, router history `createWebHistory()` or `createWebHashHistory()` in demo, the ported state modules, `guard.ts`, `App.vue`, `Pending.vue`. Scripts: `check` = `vue-tsc --noEmit`, `build:demo` = `HAILY_DEMO=/Haily vite build`, `smoke` = `playwright test --project smoke`, `visual` = `playwright test --project visual`.
- [ ] **Step 4: Run** `npm run check && npm test && npm run build && npm run build:demo` → Expected: all pass; `cargo test` in `server/` still passes (`spa.rs` hash test with the new `index.html`).
- [ ] **Step 5: Commit** "Start Vue + frappe-ui web app" and push.

### Task 2: Shells and house components

**Files:** Create `lib/shell/{AdminShell,EmployeeShell,PageHeader,AccountMenu,NotificationBell,EmployeeSearch}.vue`, `lib/components/{StatusBadge,MoneyInput,DateInput,TimeInput,Camera,MapView,Empty,Avatar,Icon,LanguageSwitcher,ThemeSwitcher}.vue`, `lib/components/index.ts`, `lib/demo/DemoBar.vue`, `pages/dev/Components.vue`; component specs `StatusBadge.spec.ts`, `MoneyInput.spec.ts`, `AdminShell.spec.ts`. Remove the matching files from `web/legacy/`.

**Interfaces:**
- Consumes: Task 1 state modules, `nav.ts` (`adminNav`, `adminTabs`, `employeeTabs`, `isActive`), `status.ts`.
- Produces: `<PageHeader :title :subtitle? :back?>` with an `actions` slot (every signed-in page starts with it); `<StatusBadge :tone :label>` (tone from `status.ts`); `<MoneyInput v-model:number>` (integer Rupiah, formats with `formatRupiah`); `<DateInput v-model:string>` (`YYYY-MM-DD`, frappe `DatePicker` with `todayLabel`/`placeholder` from `t()`); `<TimeInput v-model:number>` (minutes after midnight); `<Camera @capture="(blob) => …">` (front camera only, no file input); `<Icon name size?>` (lucide class); `AdminShell`: ≥ 768px `DesktopShell` + `Sidebar` (`adminNav`, counts badges), < 768px `MobileShell` + `MobileNav` (`adminTabs`); `EmployeeShell`: `MobileShell` + `MobileNav` (`employeeTabs`) inside a centred 480px column on wide screens.

- [ ] **Step 1: Write failing tests** — `StatusBadge` renders its label text; `MoneyInput` typing `4350000` emits `4350000` and shows `Rp4.350.000` (id); `AdminShell` at 390 shows the bottom tabs and no sidebar, at 1280 the sidebar and no bottom tabs.
- [ ] **Step 2: Run** `npm test` → FAIL (components missing).
- [ ] **Step 3: Implement** the components; wire shells into `App.vue`; `/dev/components` shows every house component; `DemoBar` uses frappe `TabButtons`.
- [ ] **Step 4: Run** `npm run check && npm test && npm run build` → pass.
- [ ] **Step 5: Commit** "Add app shells and house components" and push.

### Task 3: Sign-in, invite, reset, connect, setup

**Files:** `pages/Login.vue`, `pages/Connect.vue`, `pages/Invite.vue` (`/i/:token`), `pages/Reset.vue` (`/r/:token`), `lib/auth/{AuthLayout,LinkPage}.vue`, `pages/setup/{Setup,Step1Business,Step2Admin,Step3Location,Step4Hours,Step5Leave,Step6Employees,FinishScreen}.vue` (+ `own-employee.ts`, `types.ts` kept). Smoke routes: `/login` (no role), `/connect`.

- [ ] **Step 1:** add the routes to `ROUTES` (signed-out cases run with `role: 'admin'` but log out first in the demo by clearing the mock session — `/login` is public); run `npm run build:demo && npm run smoke` → FAIL (Pending page has no form).
- [ ] **Step 2:** implement the pages with frappe `FormControl`, `Password`, `Button`, `Select`; setup wizard keeps its six steps and finish screen (QR/links).
- [ ] **Step 3:** `npm run check && npm test && npm run build:demo && npm run smoke` → pass. Commit "Rebuild sign-in and setup screens", push.

### Task 4: Clock-in (owner checkpoint 1)

**Files:** `pages/me/Clock.vue`, `lib/attendance/{ClockResult,ClockDenied,ClockExplain,LocationChip}.vue`. Smoke: `/me/clock` (employee).

- [ ] **Step 1:** add route to `ROUTES`; smoke → FAIL.
- [ ] **Step 2:** implement; time shown from `ServerClock` (server time), camera via `<Camera>`, GPS + mock-location message as today.
- [ ] **Step 3:** checks + smoke pass; commit "Rebuild clock-in screen", push.
- [ ] **Step 4:** checkpoint: screenshot `/me/clock` and `/me` shell (390 + 1280, light + dark) from the demo build with `app.mjs`-style Playwright script into the scratchpad, send to the owner with `SendUserFile`, and continue (owner said go straight on; their reply redirects later tasks).

### Task 5: Employee home and attendance history

**Files:** `pages/me/Home.vue`, `pages/me/attendance/{List,Day,Correct}.vue`, `lib/attendance/PhotoThumb.vue`. Smoke: `/me`, `/me/attendance`, `/me/attendance/<a recorded date>`, `/me/attendance/<date>/correct`.
- [ ] Steps: routes → smoke FAIL → implement (home: today card, clock button, week, announcement/survey/policy cards, holiday names) → checks + smoke pass → commit "Rebuild employee home and attendance", push.

### Task 6: Employee requests

**Files:** `pages/me/requests/{List,Detail,New,Sent}.vue`, `lib/requests/{Sheet,TypePicker,RequestFields,AttachmentField,Segments,RequestDetail}.vue`. Smoke: the four URLs (detail with a recorded id).
- [ ] Steps: routes → FAIL → implement (all six kinds; correction/profile show their payload; attachments) → pass → commit "Rebuild employee requests", push.

### Task 7: Payslips, info, profile, policies, surveys (employee)

**Files:** `pages/me/payslips/{List,Detail}.vue`, `lib/payroll/{SlipView,DownloadLink}.vue`, `pages/me/info/{List,Detail}.vue`, `pages/me/profile/{Profile,Edit,Documents,Warnings,Assets}.vue`, `pages/me/policies/{List,Detail}.vue`, `pages/me/surveys/Answer.vue`. Smoke: every URL (recorded ids). API calls on `/me` screens keep `?mine=1` for `/surveys` and `/policies`.
- [ ] Steps: routes → FAIL → implement → pass → commit "Rebuild employee payslips, info, profile, policies and surveys", push.

### Task 8: Admin home and employees (owner checkpoint 2)

**Files:** `pages/Home.vue`, `lib/home/{ActionList,PendingCard,SetupChecklist,StatCards,WeekChart}.vue`, `pages/employees/{List,Detail}.vue`, `lib/employees/{AddEmployeePanel,EditEmployeePanel,AssetsCard,FormSegments,IssueWarningDialog,LinkDialog,Menu,OffboardDialog,ProfileCard,UploadDocumentDialog,WarningCard}.vue`. Smoke: `/`, `/employees`, `/employees/<id>` at 1280 and 390.
- [ ] Steps: routes → FAIL → implement (list = `frappe-ui/list` on ≥768, rows/cards below; panels = `Dialog` on laptop, full-height `BottomSheet` on phone) → pass → commit "Rebuild admin home and employees", push.
- [ ] Checkpoint 2: screenshots of `/employees` and `/employees/<id>` (390 + 1280, light + dark) to the owner, continue.

### Task 9: Admin attendance

**Files:** `pages/Attendance.vue`, `lib/attendance/{AdminDaily,AdminMonthly,AdminSchedule,RecordPanel,AlfaDialog,CorrectDialog,ShiftsDialog,StepNav,ViewSwitch}.vue`. Smoke: `/attendance` daily, `?view=monthly`, `?view=schedule` (whatever query the legacy page used).
- [ ] Steps: routes → FAIL → implement → pass → commit "Rebuild admin attendance", push.

### Task 10: Admin requests and payroll

**Files:** `pages/Requests.vue`, `lib/requests/{CreateDialog,RejectDialog}.vue`, `pages/payroll/{List,Detail}.vue`, `lib/payroll/{EditPayPanel,PayTable,PublishDialog,SlipDialog}.vue`. Smoke: `/requests`, `/payroll`, `/payroll/<id>`.
- [ ] Steps: routes → FAIL → implement → pass → commit "Rebuild admin requests and payroll", push.

### Task 11: Announcements, policies, surveys (admin) and More

**Files:** `pages/Announcements.vue` (tabs via `?tab=`), `lib/announcements/{DetailDialog,WritePanel}.vue`, `lib/policies/PolicyTab.vue`, `lib/surveys/SurveyTab.vue` (options one per line), `pages/announcements/SurveyResults.vue`, `pages/More.vue`. Smoke: `/announcements`, `?tab=policies`, `?tab=surveys`, `/announcements/surveys/<id>`, `/more` (390).
- [ ] Steps: routes → FAIL → implement → pass → commit "Rebuild announcements, policies, surveys and More", push.

### Task 12: Settings

**Files:** `pages/settings/{Layout,Index,Business,Locations,WorkHours,Attendance,Leave,Holidays,Admins,Activity,Backup}.vue`, `lib/settings/{LoadError,LocationForm,LogoField,NumberUnit,PurgePhotos,SettingsTitle,Toggle,WorkHoursTable}.vue` (`Toggle` → frappe `Switch`). Smoke: every settings URL.
- [ ] Steps: routes → FAIL → implement → pass → commit "Rebuild settings", push.

### Task 13: Finish and switch

**Files:** delete `web/legacy/`, `pages/Pending.vue`; modify `.github/workflows/ci.yml` (web job name "Web (Vue)", `npm run check`, `npm test`, `npm run build`, `npm run build:demo`, `npx playwright test`), `.github/workflows/pages.yml` (drop the `+layout.ts` removal), `tools/demo/record.mjs` (record v1.1 endpoints too), `web/src/lib/demo/fixtures.json`, `web/tests/visual/screens.spec.ts` + baselines, `CLAUDE.md` (stack, conventions), `docs/superpowers/specs/2026-12-10-haily-technical-design.md` (stack, 4.7), `web/README.md`, `docs/design/README.md` (Figma is no longer the reference; frappe-ui tokens), `README.md` if it names Svelte.
- [ ] **Step 1:** add `tests/smoke/budget.spec.ts`: sum of gzip sizes of the JS files `/me` loads on first paint (from the built `index.html` + preload graph) ≤ 250 KB; run → read result (FAIL means split chunks until it passes).
- [ ] **Step 2:** re-record demo fixtures against a seeded server; all smoke routes pass with data.
- [ ] **Step 3:** WebView check: run the smoke suite once with Chromium 90 if obtainable (Playwright `executablePath`); otherwise ledger a ruling and rely on `css-fallback.spec.ts`.
- [ ] **Step 4:** visual baselines: run in CI, take the artifact's actual images, look at them, commit.
- [ ] **Step 5:** full checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run check`, `npm test`, `npm run build`, `npm run smoke`, `npm run visual`; Docker build of `deploy/Dockerfile` still succeeds (`docker` if available, else CI).
- [ ] **Step 6:** commit "Switch web app to Vue + frappe-ui", push branch, then push to `main` (owner's standing instruction), confirm CI green.
