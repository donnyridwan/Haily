import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

const src = join(import.meta.dirname, '..', '..');
const GLOBAL_CSS = ['lib/theme/base.css', 'lib/theme/ui.css', 'lib/settings/settings.css'];

/*
  Components that restyle a global class on purpose (the element carries the shared class and
  the component tweaks it). Any other overlap fails: a local `.label` silently picks up the
  global `.label` rules too, which is how the tab bar and stat cards drifted from Figma.
  Rename the local class, or add it here when the element really is the shared one.
*/
const ALLOWED: Record<string, string> = {
	'lib/announcements/DetailDialog.svelte': 'spacer',
	'lib/attendance/AdminDaily.svelte': 'list-main mono',
	'lib/attendance/AdminMonthly.svelte': 'mono search-box',
	'lib/attendance/AdminSchedule.svelte': 'mono',
	'lib/attendance/AlfaDialog.svelte': 'label muted',
	'lib/attendance/ClockResult.svelte': 'textarea',
	'lib/attendance/RecordPanel.svelte': 'kv',
	'lib/attendance/ShiftsDialog.svelte': 'mono',
	'lib/attendance/ViewSwitch.svelte': 'segment segments spacer toolbar',
	'lib/auth/AuthLayout.svelte': 'card',
	'lib/components/Sidebar.svelte': 'spacer',
	'lib/employees/AddEmployeePanel.svelte': 'note',
	'lib/employees/LinkDialog.svelte': 'note',
	'lib/home/ActionList.svelte': 'phone-title',
	'lib/home/WeekChart.svelte': 'mono',
	'lib/payroll/EditPayPanel.svelte': 'mono',
	'lib/payroll/PayTable.svelte': 'mono',
	'lib/payroll/PublishDialog.svelte': 'note stack',
	'lib/payroll/SlipView.svelte': 'kv mono',
	'lib/requests/CreateDialog.svelte': 'note',
	'lib/requests/RejectDialog.svelte': 'textarea',
	'lib/requests/RequestDetail.svelte': 'kv note',
	'lib/requests/RequestFields.svelte': 'visually-hidden',
	'lib/settings/LocationForm.svelte': 'mono',
	'lib/shell/PageHeader.svelte': 'crumb',
	'routes/+page.svelte': 'chip content toolbar',
	'routes/dev/components/+page.svelte': 'mono',
	'routes/employees/+page.svelte': 'chip list-item search-box segment',
	'routes/employees/[id]/+page.svelte': 'kv note segment',
	'routes/me/+page.svelte': 'mono',
	'routes/me/attendance/+page.svelte': 'page',
	'routes/me/attendance/[date]/+page.svelte': 'page',
	'routes/me/info/+page.svelte': 'list',
	'routes/me/payslips/+page.svelte': 'hint list list-item phone',
	'routes/me/payslips/[id]/+page.svelte': 'hint mono phone',
	'routes/me/profile/+page.svelte': 'card list-item',
	'routes/me/profile/documents/+page.svelte': 'card list-item note phone',
	'routes/me/profile/warnings/+page.svelte': 'note phone',
	'routes/me/requests/+page.svelte': 'list page',
	'routes/me/requests/[id]/+page.svelte': 'note page',
	'routes/more/+page.svelte': 'list-item',
	'routes/payroll/+page.svelte': 'muted',
	'routes/payroll/[id]/+page.svelte': 'mono search-box',
	'routes/requests/+page.svelte': 'toolbar visually-hidden',
	'routes/settings/+page.svelte': 'list-item',
	'routes/settings/activity/+page.svelte': 'chip mono',
	'routes/settings/holidays/+page.svelte': 's-card-head',
	'routes/settings/backup/+page.svelte': 'check mono',
	'routes/setup/FinishScreen.svelte': 'card',
	'routes/setup/Step6Employees.svelte': 'mono'
};

/** Selectors of a stylesheet, without comments, at-rule heads or :global(...) parts. */
function selectors(css: string): string[] {
	const clean = css.replace(/\/\*[\s\S]*?\*\//g, '').replace(/:global\((?:[^()]|\([^()]*\))*\)/g, '');
	return [...clean.matchAll(/([^{};]+)\{/g)]
		.map((m) => m[1].trim())
		.filter((s) => !s.startsWith('@'))
		.flatMap((s) => s.split(',').map((x) => x.trim()));
}
const classesIn = (s: string) => [...s.matchAll(/\.([a-zA-Z][\w-]*)/g)].map((m) => m[1]);

describe('css classes', () => {
	it('components do not reuse global class names by accident', () => {
		// A global class counts when it styles an element on its own (`.label`, `.list > li`),
		// not when it only refines another class (`.s-row.wrap`, `.table .num`).
		const global = new Set(
			GLOBAL_CSS.flatMap((f) => selectors(readFileSync(join(src, f), 'utf8')))
				.map((s) => classesIn(s.split(/\s*[ >+~]\s*/)[0]))
				.filter((c) => c.length === 1)
				.map((c) => c[0])
		);
		const found: Record<string, string> = {};
		const walk = (dir: string) => {
			for (const name of readdirSync(dir)) {
				const path = join(dir, name);
				if (statSync(path).isDirectory()) walk(path);
				else if (name.endsWith('.svelte')) {
					const style = readFileSync(path, 'utf8').match(/<style[^>]*>([\s\S]*?)<\/style>/)?.[1];
					if (!style) continue;
					const hits = [...new Set(selectors(style).flatMap(classesIn))].filter((c) => global.has(c)).sort();
					if (hits.length) found[relative(src, path)] = hits.join(' ');
				}
			}
		};
		walk(src);
		expect(found).toEqual(ALLOWED);
	});
});
