import type { IconName } from '#lib/components/index.js';

type SettingsSection = { key: string; href: string; icon: IconName; label: string };

/** Settings sub-menu (Figma 08), grouped like frappe-ui's SettingsNavGroup. */
export const settingsGroups: { label: string; sections: SettingsSection[] }[] = [
	{
		label: 'ui2_settings.group.business',
		sections: [
			{ key: 'business', href: '/settings/business', icon: 'building', label: 'settings.nav.business' },
			{ key: 'locations', href: '/settings/locations', icon: 'mapPin', label: 'settings.nav.locations' },
			{ key: 'admins', href: '/settings/admins', icon: 'shield', label: 'settings.nav.admins' }
		]
	},
	{
		label: 'ui2_settings.group.work',
		sections: [
			{ key: 'hours', href: '/settings/work-hours', icon: 'clock', label: 'settings.nav.hours' },
			{ key: 'holidays', href: '/settings/holidays', icon: 'calendar', label: 'settings.nav.holidays' },
			{ key: 'attendance', href: '/settings/attendance', icon: 'camera', label: 'settings.nav.attendance' },
			{ key: 'leave', href: '/settings/leave', icon: 'sun', label: 'settings.nav.leave' }
		]
	},
	{
		label: 'ui2_settings.group.system',
		sections: [
			{ key: 'activity', href: '/settings/activity', icon: 'history', label: 'settings.nav.activity' },
			{ key: 'backup', href: '/settings/backup', icon: 'database', label: 'settings.nav.backup' }
		]
	}
];

export const settingsSections: SettingsSection[] = settingsGroups.flatMap((g) => g.sections);
