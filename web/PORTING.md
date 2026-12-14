# Porting a screen from Svelte to Vue + frappe-ui (temporary guide, deleted when the rebuild is done)

The old SvelteKit app lives in `web/legacy/src` (reference only, not built). The new app is in
`web/src`: Vue 3 `<script setup lang="ts">`, vue-router, Tailwind 3 with the frappe-ui preset.
Read `CLAUDE.md` first. Design: `docs/superpowers/specs/2026-12-14-haily-frappe-ui-design.md`.

## The job

Rebuild each legacy screen of your area as a Vue page with frappe-ui components. Same features,
fields, validation, flows, API calls (same paths **and query strings** — the demo data is keyed
on them), same i18n keys. Only the look changes: frappe-ui's design (Frappe HR / Frappe CRM style).
When a file is rebuilt, `git rm` its legacy copy. Do not edit files outside your area, except to
**add** keys to i18n JSON files (see i18n below).

## Where things go

- Pages: `src/pages/<file>.vue`; the URL → file table is in `src/router.ts` (do not edit it; a
  page file that exists is picked up automatically, missing ones show `pages/Pending.vue`).
  Route params: `useRoute().params.id`; query: `useRoute().query.tab`; navigate: `useRouter().push('/x')`
  (also `.replace`), links: `<RouterLink to="/x">` or frappe `Button`/`ListRow`/`SidebarItem` `route` prop.
- Area components: `src/lib/<area>/<Name>.vue`. Framework-free logic stays in `src/lib/<area>/*.ts`
  (already there, with tests) — reuse it; add tests for any new logic (`*.spec.ts`, Vitest).

## Already built (use these)

- `#lib/shell/PageHeader.vue` — every signed-in page starts with it. Props: `title`, `back?` (URL),
  `crumb?` (parent name; laptop shows crumb > title), `count?`, `bell?` (default true), `close?` (X
  instead of arrow). Default slot = action buttons (right side). It teleports into the shell header.
  Page content goes below it, e.g. `<div class="flex flex-col gap-4 p-4 md:p-6">`.
- `#lib/components/index.js`: `Icon` (`name` from `icons.ts`, `size`), `StatusBadge` (`tone`
  green|red|amber|blue|gray + `label` — statuses always carry the word), `Modal` (use instead of
  frappe `Dialog`: `v-model:open`, `title`, `description`, `size`; default slot = body, `#actions="{ close }"`),
  `MoneyInput` (`v-model` integer Rupiah), `Camera` (`@photo(blob,url)`, `@error(code)`), `MapView`,
  `Avatar` (`name`, `src`, `size` xs…3xl), `Empty` (`icon`, `title`, `text`, slot = action),
  `ThemeSwitcher`, `LanguageSwitcher`, `toast.show(text, 'ok'|'error')`, `dayStatus`, `requestTone`,
  `adminNav`/`employeeTabs`/`isActive`.
- `#lib/api/client.js` (`get`, `post`, `patch`, `put`, `del`, `upload`, `qs`, `ApiError`) and
  `#lib/api/useGet.js` (`const { data, error, loading, reload } = useGet<T>(() => path)`; `error`
  is a server code: show `tError(error)`).
- State: `session` (`#lib/session.js`), `i18n`/`t`/`tError`/`formatRupiah`… (`#lib/i18n/index.js`),
  `theme`, `app`/`isApp` (`#lib/app/native.js`), `counts`, `notifications`, `viewport.phone`
  (`#lib/viewport.js`, true below 768px), `ServerClock` (`reactive(new ServerClock())`).
- Shared pieces already rebuilt: `#lib/attendance/PhotoThumb.vue`, `#lib/attendance/LocationChip.vue`
  (`@change`), `#lib/requests/AttachmentField.vue` (`v-model:file`), `#lib/employees/WarningCard.vue`,
  `#lib/settings/{LoadError (@retry), NumberUnit, Toggle (v-model:checked, @change), LogoField (@file, @remove, removable), LocationForm (v-model), SettingsTitle}.vue`.
- Reference page: `src/pages/me/policies/List.vue`.

## frappe-ui

Import from `'frappe-ui'` (lists from `'frappe-ui/list'`). Docs are in
`node_modules/frappe-ui/src/components/<Name>/<Name>.md` (+ `types.ts`, `*.api.md`); the list
docs are in `node_modules/frappe-ui/src/molecules/list/list.md`. Use: `Button` (`variant`
solid|subtle|outline|ghost, `theme`, `label`, `#prefix`/`#icon` slots, `route`, `loading`),
`TextInput` (`type` text/number/email/password/date/time/tel, `label`, `description`, `error`,
`#prefix`/`#suffix`), `Textarea`, `Select` (`options` [{label,value}], always pass
`:empty-text="t('common.no_results')"`), `Checkbox`, `Switch`, `Radio`, `TabButtons`, `Tabs`,
`Badge`, `Alert` (`theme` red/amber/blue/green, `title`, `description`), `ErrorMessage`,
`Popover`, `Dropdown`, `Tooltip`, `BottomSheet`, `Progress`, `Spinner`, `ItemListRow`,
`List`/`ListHeader`/`ListHeaderCell`/`ListRow`/`ListCell` (responsive `columns` per breakpoint).

**Do not use** (they print English we cannot translate): `DatePicker`, `DateRangePicker`,
`DateTimePicker`, `TimePicker` (use `TextInput type="date"/"time"` — native pickers),
frappe `Dialog` directly (use `Modal`), `KeyboardShortcutsDialog`, `Breadcrumbs`. Avoid
`FormControl` (pulls in all pickers; use `TextInput`/`Select`/`Textarea` with `label`). Give
every icon-only button an `aria-label` with `t()`.

## Layout: laptop and phone

One breakpoint: Tailwind `md` (768px). The admin area runs on both laptop (sidebar) and phone
(bottom tabs); the employee area (`/me…`) is a 480px phone column everywhere.
- Tables become `List` with `columns` like `{ base: ['minmax(0,1fr)', 'auto'], md: ['minmax(0,2fr)', '140px', '120px', 'auto'] }`
  and `class="hidden md:block"` on cells that only show on laptop; on phone a row shows a
  two-line summary (name + sub-line, status on the right). Nothing may overflow 390px.
- Legacy side panels (`<Dialog panel>`) become `Modal` (size `xl`–`2xl`).
- Legacy `.hide-phone` → `max-md:hidden`, `.hide-laptop` → `md:hidden`.

## Styling

Tailwind utilities in the template; `<style scoped>` only when utilities cannot express it.
Colours only through frappe tokens: `text-ink-gray-{1..9}`, `text-ink-{red,green,amber,blue}-{1..9}`,
`bg-surface-{base,gray-1..10,red-1..10,…}`, `border-outline-gray-{1..9}` (also red/blue/amber/green).
No hex/rgb, no `bg-blue-500`-style palette classes, no `[#…]` (the test `lib/theme/colors.spec.ts` fails).
Type: `text-xs|sm|base|lg|xl|2xl` (+ `-medium`/`-semibold`, e.g. `text-base-medium`), paragraphs
`text-p-sm|p-base`. Radius `rounded`, `rounded-lg`. Old → new:

| legacy | new |
|---|---|
| `.hint` / `--text-secondary` | `text-p-sm text-ink-gray-5` / `text-ink-gray-5` |
| `--text-primary` / `--text-body` | `text-ink-gray-8` / `text-ink-gray-7` |
| `--text-tertiary` | `text-ink-gray-4` |
| `.small` / `.medium` / `.mono` / `.ellipsis` | `text-sm` / `font-medium` / `font-mono tabular-nums` / `truncate` |
| `.card` | `rounded-lg border border-outline-gray-2 bg-surface-base` (+`p-4`) |
| `--bg-muted` / `--bg-subtle` / `--bg-inverse` | `bg-surface-gray-2` / `bg-surface-gray-1` / `bg-surface-gray-9 text-ink-gray-1` |
| `--border-default` / `--border-subtle` | `border-outline-gray-2` / `border-outline-gray-1` |
| `.note[data-tone=x]` | `Alert theme="x"` |
| `.field` + `.label` + `.input` | `TextInput :label="…"` |
| `.field-error` | `ErrorMessage :message="…"` |
| `--status-<c>-bg/-text`, `--accent-<c>` | `bg-surface-<c>-2 text-ink-<c>-7`, `bg-surface-<c>-6` (yellow → amber) |
| `--tint-*` (avatars, shift colours) | `bg-surface-{blue,green,violet,red,amber,teal}-2` |

## i18n

All visible text and aria labels through `t()`. Reuse the legacy keys. New strings: add the same
key to `src/lib/i18n/id/<area>.json` and `src/lib/i18n/en/<area>.json` (read as `t('<area>.key')`).
Do not edit `src/lib/i18n/id.json` / `en.json` (shared; another agent may edit them too).

## Svelte → Vue

`$state` → `ref`, `$derived` → `computed`, `$effect` → `watch`/`watchEffect`/`onMounted`,
`$props` → `defineProps`/`withDefaults`, `$bindable` → `defineModel`, snippets → slots,
`{#each}` → `v-for` with `:key`, `{#if}` → `v-if`, `bind:value` → `v-model`, `onclick` → `@click`,
`goto` → `router.push`, `page.url` → `useRoute()`, callback props (`onsave`) → `emit('save')`.

## Checks (all must pass before you finish)

```
cd web
npm run check                                     # vue-tsc
CHROMIUM_PATH=/opt/pw-browsers/chromium npm test  # unit + colour + i18n tests
npm run build:demo
CHROMIUM_PATH=/opt/pw-browsers/chromium npx playwright test --project smoke
```

Add every URL of your area to `tests/smoke/routes/<area>.json` (`[{ "path": "/me/x", "role": "employee" }]`,
use real ids from `src/lib/demo/fixtures.json`). The smoke test opens each at 1280 and 390 wide
and fails on script errors, the placeholder page, horizontal overflow, or frappe-ui English.
Screens whose endpoint is missing from the demo data (v1.1 features) show an error state —
that is fine. Look at your screens: `node tests/shot.mjs <admin|employee> <path> <width> <out.png> [dark]`
(screenshot of the demo build) and fix what looks wrong, in light and dark.
