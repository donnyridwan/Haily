import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-vue';
import { createMemoryHistory, createRouter } from 'vue-router';
import Setup from '../../pages/setup/Setup.vue';
import { i18n, t } from '#lib/i18n/index.js';

/** Field by its label; frappe-ui appends a screen-reader "(required)" to required ones. */
const field = (label: string) => new RegExp(`^${label}`);
import { session } from '#lib/session.js';

describe('Setup wizard', () => {
	it('moves from step 1 to step 2 once the business has a name', async () => {
		i18n.locale = 'id';
		session.pub = { needs_setup: true, name: null, logo_url: null, locale: 'id', version: 'test' };
		session.loaded = true;
		const router = createRouter({ history: createMemoryHistory(), routes: [{ path: '/setup', component: Setup }] });
		await router.push('/setup');
		await router.isReady();
		const screen = await render(Setup, { global: { plugins: [router] } });

		await expect.element(screen.getByRole('heading', { level: 1 })).toHaveTextContent(t('setup.business_title'));
		await screen.getByLabelText(field(t('setup.business_name'))).fill('Toko Maju Jaya');
		await screen.getByRole('button', { name: t('common.continue') }).click();

		await expect.element(screen.getByRole('heading', { level: 1 })).toHaveTextContent(t('setup.admin_title'));
		expect(router.currentRoute.value.fullPath).toBe('/setup?step=2');
		await expect.element(screen.getByLabelText(field(t('setup.full_name')))).toBeVisible();
		// Step 2 offers a way back; the business name typed in step 1 is kept.
		await screen.getByRole('button', { name: t('common.back') }).click();
		await expect.element(screen.getByLabelText(field(t('setup.business_name')))).toHaveValue('Toko Maju Jaya');
	});
});
