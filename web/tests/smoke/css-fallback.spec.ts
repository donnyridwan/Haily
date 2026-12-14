import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import postcss from 'postcss';
import { BUILD } from '../demo-server.js';

// Android WebViews older than Chrome 111 know neither oklch() nor color-mix(): outside an
// @supports block every such colour needs a plain fallback earlier in the same rule.
const MODERN = /oklch\(|oklab\(|color-mix\(|color\(display-p3/;

test('every modern colour has a fallback for old WebViews', () => {
	const dir = join(BUILD, '_app', 'immutable');
	const missing: string[] = [];
	for (const file of readdirSync(dir).filter((f) => f.endsWith('.css'))) {
		postcss.parse(readFileSync(join(dir, file), 'utf8')).walkRules((rule) => {
			for (let p = rule.parent; p; p = p.parent) if (p.type === 'atrule' && (p as postcss.AtRule).name === 'supports') return;
			const seen = new Set<string>();
			rule.each((node) => {
				if (node.type !== 'decl') return;
				// Left alone: colours inside inline SVG images, and custom properties that only feed
				// decorations (spinner track, gradient fades). Theme tokens get their fallback first.
				const decorative = node.value.includes('url(') || (node.prop.startsWith('--') && !node.prop.match(/^--(ink|surface|outline)-/));
				if (MODERN.test(node.value) && !decorative && !seen.has(node.prop)) missing.push(`${file}: ${rule.selector} { ${node.prop}: ${node.value} }`);
				seen.add(node.prop);
			});
		});
	}
	expect(missing.slice(0, 20)).toEqual([]);
});

// dvh/svh/lvh came with Chrome 108; without a vh fallback the employee shell has no height.
test('every dynamic viewport height has a vh fallback', () => {
	const dir = join(BUILD, '_app', 'immutable');
	const missing: string[] = [];
	for (const file of readdirSync(dir).filter((f) => f.endsWith('.css'))) {
		postcss.parse(readFileSync(join(dir, file), 'utf8')).walkRules((rule) => {
			for (let p = rule.parent; p; p = p.parent) if (p.type === 'atrule' && (p as postcss.AtRule).name === 'supports') return;
			const seen = new Set<string>();
			rule.each((node) => {
				if (node.type !== 'decl') return;
				if (/\d[dsl]vh\b/.test(node.value) && !seen.has(node.prop)) missing.push(`${file}: ${rule.selector} { ${node.prop}: ${node.value} }`);
				seen.add(node.prop);
			});
		});
	}
	expect(missing).toEqual([]);
});
