import { describe, expect, it } from 'vitest';
import { isThemePreference, resolveTheme } from './theme.js';

describe('resolveTheme', () => {
	it('follows an explicit choice', () => {
		expect(resolveTheme('light', true)).toBe('light');
		expect(resolveTheme('dark', false)).toBe('dark');
	});
	it('follows the system when asked', () => {
		expect(resolveTheme('system', true)).toBe('dark');
		expect(resolveTheme('system', false)).toBe('light');
	});
	it('validates stored values', () => {
		expect(isThemePreference('dark')).toBe(true);
		expect(isThemePreference('blue')).toBe(false);
		expect(isThemePreference(null)).toBe(false);
	});
});
