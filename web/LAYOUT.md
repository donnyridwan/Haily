# Layout rebuild guide (temporary; deleted when the layout rebuild is done)

The screens are already Vue + frappe-ui, but their **layout** is still the old design (bordered
cards everywhere, boxed tables in empty pages, detail pages made of cards, forms stretching
across wide screens). Rebuild the layout of your area in the **Frappe CRM / Helpdesk** style.
Behaviour, fields, API calls (paths and query strings), i18n keys, routes and validation stay
exactly as they are — this is a layout change only. Read `CLAUDE.md` first.

## Already done (do not change)

- Shells (`src/lib/shell/`): laptop sidebar `AppSidebar.vue` for admins **and employees**
  (header = business + person, opens the account menu; search; Notifikasi item; menus). The
  laptop page header no longer shows a bell (the sidebar has notifications); the phone header
  still does. Phone: bottom tabs, unchanged.
- Layout pieces in `src/lib/layout/` (`import { … } from '#lib/layout/index.js'`):
  - `ListPage` — list views. Slots: `#toolbar` (left: view tabs, search), `#filters` (right:
    selects, toggles), default (the list, edge to edge), `#footer` (count, e.g. "9 karyawan").
    Toolbar and footer stick.
  - `DetailPage` — record pages. Default slot = main area (title block, tabs, tab content);
    `#side` = side panel (340px on ≥1024px, first and full width below).
  - `SideSection` — collapsible section (`title`, `collapsed`, `#actions`), for side panels
    and long pages. No borders around it except a divider below.
  - `Fields` — label/value rows from `items: [{ label, value }]` (empty → "–").
  - `Page` — content container for forms, dashboards, settings sections and all employee
    screens: `size="narrow"` (max 672px: forms, employee screens), `medium` (896px),
    `wide` (1152px: dashboards).
  - `Section` — titled block inside a Page (title, description, `#actions`), no card.

## Rules

1. **No card around page content.** Remove `rounded-lg border … p-4` wrappers whose job was
   "a box on the page". Group with `Section`/`SideSection` and thin dividers
   (`divide-y divide-outline-gray-1`, `border-b border-outline-gray-1`). Keep a border only
   where it means something: an input-like tile, a selectable option, a stat tile, a
   highlighted notice (`Alert`), a list inside a dialog.
2. **Lists** (any page whose main job is a list): `PageHeader` (title, count, main action),
   then `ListPage` with view tabs + search in `#toolbar`, filters in `#filters`, the frappe
   `List` edge to edge in the default slot (rows padded `px-4 md:px-5`, header row
   included), and a count in `#footer`. Empty and error states sit in the list area,
   centred (`Empty`, `ErrorMessage`/`LoadError`).
3. **Records** (employee profile, payroll period, request detail, survey results…):
   `DetailPage`. Main: a title block (avatar/name/badges/actions) with frappe `Tabs` or
   `TabButtons` underneath, tab content below without cards. Side: `SideSection`s with
   `Fields` and small actions.
4. **Forms, settings sections, dashboards, employee screens:** `Page` with the right size,
   content in `Section`s. Dialog forms stay in `Modal`.
5. **Employee area (`/me…`)**: every page body goes in `<Page size="narrow">`. On laptop it
   now sits next to a sidebar; on phone it is the same as before. Lists in the employee
   area (announcements, requests, payslips, history) are divided lists (`divide-y`), not
   cards stacked with gaps. The clock-in screen keeps its full-height phone flow on phone and
   sits in a narrow centred column on laptop.
6. **Phone (390px):** same structure in one column. Toolbars may scroll sideways
   (`overflow-x-auto`) instead of wrapping into three rows. No horizontal page overflow.
7. Typography: page title is the header's; section titles `text-lg-semibold`; body
   `text-base`/`text-p-base`; secondary `text-ink-gray-5`. Spacing on a 4px grid; section gap
   `gap-6` on laptop, `gap-4` on phone.
8. Colors only through tokens (test). All text through `t()`; new keys only in
   `src/lib/i18n/{id,en}/<area>.json` files of your area (create `ui2_<area>.json` if the
   area file belongs to another agent). Statuses always with words.

## Checks (all must pass)

```
cd web
npm ci                                            # once, in a fresh worktree
npm run check
CHROMIUM_PATH=/opt/pw-browsers/chromium npm test
npm run build:demo
CHROMIUM_PATH=/opt/pw-browsers/chromium npx playwright test --project=smoke
```

Look at every screen of your area, laptop and phone, light and dark:
`node tests/shot.mjs <admin|employee> <path> <1280|390> <out.png> [dark]`, and open dialogs
with a small Playwright script. Fix what looks wrong. The screenshot suite (`--project=visual`)
will fail — baselines are refreshed later from CI; ignore it.
