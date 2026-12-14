import type { IconName } from './icons.js';

export type NavItem = {
	key: string;
	href: string;
	icon: IconName;
	/** i18n key of the label. */
	label: string;
	/** Small counter shown next to the label (e.g. pending requests). */
	count?: number;
	/** Only active on this exact path, not on subpages (used for section home pages). */
	exact?: boolean;
};

/** Is `href` the current section? `/` only matches itself; others match their subpages too. */
export function isActive(href: string, current: string, exact = false): boolean {
	const clean = (p: string) => (p.length > 1 ? p.replace(/\/+$/, '') : p);
	const h = clean(href);
	const c = clean(current);
	if (h === '/' || exact) return c === h;
	return c === h || c.startsWith(`${h}/`);
}

/** Admin sidebar on laptop: the 7 menus from the PRD. */
export const adminNav: NavItem[] = [
	{ key: 'home', href: '/', icon: 'home', label: 'nav.home' },
	{ key: 'employees', href: '/employees', icon: 'users', label: 'nav.employees' },
	{ key: 'attendance', href: '/attendance', icon: 'clock', label: 'nav.attendance' },
	{ key: 'requests', href: '/requests', icon: 'inbox', label: 'nav.requests' },
	{ key: 'payroll', href: '/payroll', icon: 'wallet', label: 'nav.payroll' },
	{ key: 'announcements', href: '/announcements', icon: 'megaphone', label: 'nav.announcements' },
	{ key: 'settings', href: '/settings', icon: 'settings', label: 'nav.settings' }
];

/** Employee bottom tabs on phone. */
export const employeeTabs: NavItem[] = [
	{ key: 'home', href: '/me', icon: 'home', label: 'nav.home', exact: true },
	{ key: 'attendance', href: '/me/attendance', icon: 'clock', label: 'nav.attendance' },
	{ key: 'requests', href: '/me/requests', icon: 'inbox', label: 'nav.requests' },
	{ key: 'payslip', href: '/me/payslips', icon: 'wallet', label: 'nav.payslip' },
	{ key: 'profile', href: '/me/profile', icon: 'user', label: 'nav.profile' }
];

/** Employee sidebar on laptop: the tabs plus announcements and company policies. */
export const employeeNav: NavItem[] = [
	...employeeTabs,
	{ key: 'info', href: '/me/info', icon: 'megaphone', label: 'nav.announcements' },
	{ key: 'policies', href: '/me/policies', icon: 'file', label: 'policies.my_title' }
];

/** Admin bottom tabs on phone. */
export const adminTabs: NavItem[] = [
	{ key: 'home', href: '/', icon: 'home', label: 'nav.home' },
	{ key: 'employees', href: '/employees', icon: 'users', label: 'nav.employees' },
	{ key: 'requests', href: '/requests', icon: 'inbox', label: 'nav.requests' },
	{ key: 'attendance', href: '/attendance', icon: 'clock', label: 'nav.attendance' },
	{ key: 'more', href: '/more', icon: 'more', label: 'nav.more' }
];
