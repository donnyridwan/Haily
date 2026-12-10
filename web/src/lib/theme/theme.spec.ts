import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';
import { isThemePreference, resolveTheme } from './theme.svelte.js';

const webRoot = join(import.meta.dirname, '..', '..', '..');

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

describe('tokens', () => {
	it('web copy matches docs/design/tokens.css', () => {
		const docs = readFileSync(join(webRoot, '..', 'docs', 'design', 'tokens.css'), 'utf8');
		const web = readFileSync(join(webRoot, 'src', 'lib', 'theme', 'tokens.css'), 'utf8');
		expect(web).toBe(docs);
	});

	it('defines every light variable for dark too', () => {
		const css = readFileSync(join(webRoot, 'src', 'lib', 'theme', 'tokens.css'), 'utf8');
		const block = (selector: string) => {
			const start = css.indexOf(selector);
			return css.slice(start, css.indexOf('}', start));
		};
		const vars = (s: string) => [...s.matchAll(/(--[\w-]+):/g)].map((m) => m[1]).sort();
		expect(vars(block("[data-theme='dark']"))).toEqual(vars(block("[data-theme='light']")));
	});

	it('components and routes use no raw colors', () => {
		const files: string[] = [];
		const walk = (dir: string) => {
			for (const name of readdirSync(dir)) {
				const path = join(dir, name);
				if (statSync(path).isDirectory()) walk(path);
				else if (/\.(svelte|css|ts)$/.test(name) && !name.endsWith('.spec.ts')) files.push(path);
			}
		};
		walk(join(webRoot, 'src'));
		const raw = /#[0-9a-fA-F]{3,8}\b|\b(?:rgb|rgba|hsl|hsla|oklch)\(/;
		const offenders = files
			.filter((f) => !f.endsWith(join('theme', 'tokens.css')))
			.filter((f) => raw.test(readFileSync(f, 'utf8')))
			.map((f) => relative(webRoot, f));
		expect(offenders).toEqual([]);
	});
});
