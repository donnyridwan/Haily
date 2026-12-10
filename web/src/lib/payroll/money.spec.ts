import { afterEach, describe, expect, it } from 'vitest';
import { i18n } from '#lib/i18n/index.svelte.js';
import { cleanLines, formatAmount, sumLines, takeHome } from './money.js';

describe('payroll money', () => {
	afterEach(() => i18n.set('id'));

	it('take-home is base plus allowances minus deductions', () => {
		const allowances = [
			{ label: 'Uang makan', amount: 300_000 },
			{ label: 'Transport', amount: 200_000 }
		];
		const deductions = [{ label: 'BPJS Kesehatan', amount: 150_000 }];
		expect(takeHome(4_000_000, allowances, deductions)).toBe(4_350_000);
	});

	it('handles empty lines and a missing base', () => {
		expect(takeHome(0, [], [])).toBe(0);
		expect(takeHome(NaN, [{ label: 'x', amount: 5 }], [])).toBe(5);
		expect(sumLines([{ label: 'a', amount: NaN }, { label: 'b', amount: 2 }])).toBe(2);
	});

	it('can go negative when deductions exceed earnings (shown, not hidden)', () => {
		expect(takeHome(100, [], [{ label: 'Kasbon', amount: 300 }])).toBe(-200);
	});

	it('drops blank rows and trims labels before saving', () => {
		expect(
			cleanLines([
				{ label: '  Uang makan ', amount: 300_000 },
				{ label: '', amount: 0 },
				{ label: '', amount: 10 }
			])
		).toEqual([
			{ label: 'Uang makan', amount: 300_000 },
			{ label: '', amount: 10 }
		]);
	});

	it('formats table amounts per locale without Rp', () => {
		expect(formatAmount(4_350_000)).toBe('4.350.000');
		i18n.set('en');
		expect(formatAmount(4_350_000)).toBe('4,350,000');
		expect(formatAmount(-120_000)).toBe('-120,000');
	});
});
