import type { IconName } from '#lib/components/index.js';

/** Settings sub-menu (Figma 08, in route order). */
export const settingsSections: { key: string; href: string; icon: IconName; label: string }[] = [
	{ key: 'business', href: '/settings/business', icon: 'building', label: 'settings.nav.business' },
	{ key: 'locations', href: '/settings/locations', icon: 'mapPin', label: 'settings.nav.locations' },
	{ key: 'hours', href: '/settings/work-hours', icon: 'clock', label: 'settings.nav.hours' },
	{ key: 'holidays', href: '/settings/holidays', icon: 'calendar', label: 'settings.nav.holidays' },
	{ key: 'attendance', href: '/settings/attendance', icon: 'camera', label: 'settings.nav.attendance' },
	{ key: 'leave', href: '/settings/leave', icon: 'sun', label: 'settings.nav.leave' },
	{ key: 'admins', href: '/settings/admins', icon: 'shield', label: 'settings.nav.admins' },
	{ key: 'activity', href: '/settings/activity', icon: 'history', label: 'settings.nav.activity' },
	{ key: 'backup', href: '/settings/backup', icon: 'database', label: 'settings.nav.backup' }
];
