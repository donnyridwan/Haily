import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import Sidebar from './Sidebar.svelte';
import { adminNav } from './nav.js';
import { i18n } from '../i18n/index.svelte.js';

const props = {
	business: { name: 'Toko Maju Jaya', initials: 'TM' },
	items: adminNav.map((i) => (i.key === 'requests' ? { ...i, count: 5 } : i)),
	current: '/employees/7',
	setup: { done: 4, total: 6, next: 'Jam kerja & jatah cuti', href: '/setup' },
	account: { name: 'Hendra Wijaya', initials: 'HW', mode: 'business' as const }
};

describe('Sidebar', () => {
	it('shows the 7 admin menus with the current one marked', async () => {
		i18n.locale = 'id';
		await render(Sidebar, props);
		const nav = page.getByRole('navigation');
		expect(nav.getByRole('link').elements()).toHaveLength(7);
		await expect
			.element(page.getByRole('link', { name: 'Karyawan' }))
			.toHaveAttribute('aria-current', 'page');
		await expect.element(page.getByText('Toko Maju Jaya')).toBeVisible();
		await expect.element(page.getByText('Kelola usaha')).toBeVisible();
	});

	it('shows setup progress and the request counter', async () => {
		i18n.locale = 'id';
		const { container } = await render(Sidebar, props);
		await expect.element(page.getByText('4/6')).toBeVisible();
		const fill = container.querySelector('.progress-fill') as HTMLElement;
		expect(fill.style.width).toBe('67%');
		expect(container.querySelector('.menu-count')?.textContent).toBe('5');
	});

	it('is 220px wide like the Figma frame', async () => {
		const { container } = await render(Sidebar, props);
		expect((container.querySelector('aside') as HTMLElement).offsetWidth).toBe(220);
	});
});
