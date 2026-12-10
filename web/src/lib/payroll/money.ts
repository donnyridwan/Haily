/**
 * Live preview math for the edit-pay panel. The server computes the stored
 * totals; this mirrors its rule: take-home = base + allowances − deductions.
 * No tax or BPJS is ever calculated (payroll is manual by design).
 */
import { i18n } from '#lib/i18n/index.svelte.js';
import type { Line } from './types.js';

export function sumLines(lines: readonly Line[]): number {
	return lines.reduce((total, l) => total + (Number.isFinite(l.amount) ? l.amount : 0), 0);
}

export function takeHome(base: number, allowances: readonly Line[], deductions: readonly Line[]): number {
	return (base || 0) + sumLines(allowances) - sumLines(deductions);
}

/** Lines as the server wants them: trimmed labels, fully blank rows dropped. */
export function cleanLines(lines: readonly Line[]): Line[] {
	return lines
		.map((l) => ({ label: l.label.trim(), amount: l.amount || 0 }))
		.filter((l) => l.label !== '' || l.amount !== 0);
}

/** Amount without "Rp" for table cells: `4.350.000` (ID) / `4,350,000` (EN). */
export function formatAmount(amount: number): string {
	const digits = new Intl.NumberFormat(i18n.locale === 'id' ? 'id-ID' : 'en-US', { maximumFractionDigits: 0 }).format(
		Math.abs(Math.trunc(amount))
	);
	return `${amount < 0 ? '-' : ''}${digits}`;
}
