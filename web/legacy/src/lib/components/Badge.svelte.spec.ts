import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import Badge from './Badge.svelte';

describe('Badge', () => {
	it('always shows its label next to the color dot', async () => {
		const { container } = await render(Badge, { tone: 'green', label: 'Hadir' });
		await expect.element(page.getByText('Hadir')).toBeVisible();
		const dot = container.querySelector('.dot');
		expect(dot?.getAttribute('aria-hidden')).toBe('true');
		expect(container.querySelector('[data-tone="green"]')).not.toBeNull();
	});

	it('uses the status color token for the dot', async () => {
		const { container } = await render(Badge, { tone: 'red', label: 'Ditolak' });
		const dot = container.querySelector('.dot') as HTMLElement;
		document.documentElement.style.setProperty('--status-red-text', 'rgb(1, 2, 3)');
		expect(getComputedStyle(dot).backgroundColor).toBe('rgb(1, 2, 3)');
		document.documentElement.style.removeProperty('--status-red-text');
	});
});
