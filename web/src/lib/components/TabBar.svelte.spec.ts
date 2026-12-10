import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import TabBar from './TabBar.svelte';
import { employeeTabs } from './nav.js';
import { i18n } from '../i18n/index.svelte.js';

describe('TabBar', () => {
	it('marks the current tab and shows every label', async () => {
		i18n.locale = 'id';
		await render(TabBar, { items: employeeTabs, current: '/me/requests/3' });
		for (const name of ['Beranda', 'Kehadiran', 'Pengajuan', 'Slip', 'Profil']) {
			await expect.element(page.getByRole('link', { name })).toBeVisible();
		}
		await expect
			.element(page.getByRole('link', { name: 'Pengajuan' }))
			.toHaveAttribute('aria-current', 'page');
		await expect.element(page.getByRole('link', { name: 'Beranda' })).not.toHaveAttribute('aria-current');
	});

	it('switches language without reloading', async () => {
		i18n.locale = 'id';
		await render(TabBar, { items: employeeTabs, current: '/me' });
		await expect.element(page.getByRole('link', { name: 'Slip' })).toBeVisible();
		i18n.locale = 'en';
		await expect.element(page.getByRole('link', { name: 'Payslip' })).toBeVisible();
		i18n.locale = 'id';
	});
});
