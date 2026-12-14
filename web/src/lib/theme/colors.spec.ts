import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

const webRoot = join(import.meta.dirname, '..', '..', '..');

function files(dir: string, out: string[] = []): string[] {
	for (const name of readdirSync(dir)) {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) files(path, out);
		else if (/\.(vue|css|ts)$/.test(name) && !name.endsWith('.spec.ts')) out.push(path);
	}
	return out;
}

/** Colours come from frappe-ui's semantic tokens (surface-*, ink-*, outline-*), which flip in dark mode. */
const RAW = [
	/#[0-9a-fA-F]{3,8}\b/, // hex
	/\b(?:rgb|rgba|hsl|hsla|oklch)\(/, // colour functions
	/\b(?:bg|text|border|ring|fill|stroke|from|to|via|divide|outline|decoration|shadow|accent|caret)-\[(?:#|rgb|hsl|oklch)/, // arbitrary colours
	/\b(?:bg|text|border|ring|fill|stroke|divide|from|to|via)-(?:gray|red|blue|green|amber|yellow|orange|teal|cyan|violet|purple|pink|black|white)(?:-\d{2,3})?\b/ // raw palette
];

describe('colours', () => {
	it('src uses no raw colours', () => {
		const offenders = files(join(webRoot, 'src'))
			.map((f) => ({ f, text: readFileSync(f, 'utf8') }))
			.flatMap(({ f, text }) => RAW.filter((re) => re.test(text)).map((re) => `${relative(webRoot, f)} ${re.exec(text)![0]}`));
		expect(offenders).toEqual([]);
	});
});
