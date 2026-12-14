/**
 * Theme preference: light, dark, or follow the system. The resolved theme is
 * written to `<html data-theme>`, which switches the variables in tokens.css.
 *
 * Until accounts exist (M1) the choice is kept in localStorage; after that the
 * server stores it per user and this module is seeded from the session.
 */

import { reactive } from 'vue';

export type ThemePreference = 'light' | 'dark' | 'system';
export type ResolvedTheme = 'light' | 'dark';

export const THEME_STORAGE_KEY = 'haily.theme';
export const THEME_PREFERENCES: readonly ThemePreference[] = ['light', 'dark', 'system'];

export function isThemePreference(value: unknown): value is ThemePreference {
	return value === 'light' || value === 'dark' || value === 'system';
}

export function resolveTheme(pref: ThemePreference, systemPrefersDark: boolean): ResolvedTheme {
	if (pref === 'system') return systemPrefersDark ? 'dark' : 'light';
	return pref;
}

const DARK_QUERY = '(prefers-color-scheme: dark)';

class ThemeState {
	preference: ThemePreference = 'system';
	systemDark = false;
	get resolved(): ResolvedTheme {
		return resolveTheme(this.preference, this.systemDark);
	}

	/** Read the saved choice and start following the system setting. Call once at start-up. */
	init(): () => void {
		if (typeof window === 'undefined') return () => {};
		const saved = safeGet(THEME_STORAGE_KEY);
		if (isThemePreference(saved)) this.preference = saved;
		const mq = window.matchMedia(DARK_QUERY);
		this.systemDark = mq.matches;
		const onChange = (e: MediaQueryListEvent) => (this.systemDark = e.matches);
		mq.addEventListener('change', onChange);
		return () => mq.removeEventListener('change', onChange);
	}

	set(pref: ThemePreference) {
		this.preference = pref;
		safeSet(THEME_STORAGE_KEY, pref);
	}
}

function safeGet(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}

function safeSet(key: string, value: string) {
	try {
		localStorage.setItem(key, value);
	} catch {
		// Private mode or storage disabled: the choice lasts for this visit only.
	}
}

export const theme = reactive(new ThemeState());
