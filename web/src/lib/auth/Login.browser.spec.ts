import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-vue';
import { createMemoryHistory, createRouter } from 'vue-router';
import Login from '../../pages/Login.vue';
import { i18n, t } from '#lib/i18n/index.js';

/** Field by its label; frappe-ui appends a screen-reader "(required)" to required ones. */
const field = (label: string) => new RegExp(`^${label}`);

function setup() {
	const router = createRouter({
		history: createMemoryHistory(),
		routes: [
			{ path: '/login', component: Login },
			{ path: '/:rest(.*)*', component: { render: () => null } }
		]
	});
	router.push('/login');
	return render(Login, { global: { plugins: [router] } });
}

function failWith(status: number, code: string) {
	const fetch = vi.fn(async () => new Response(JSON.stringify({ error: { code } }), { status, headers: { 'Content-Type': 'application/json' } }));
	vi.stubGlobal('fetch', fetch);
	return fetch;
}

afterEach(() => vi.unstubAllGlobals());

describe('Login', () => {
	i18n.locale = 'id';

	it('renders the sign-in fields', async () => {
		const screen = await setup();
		await expect.element(screen.getByRole('heading', { level: 1 })).toHaveTextContent(t('auth.sign_in_to', { name: 'HAILY' }));
		await expect.element(screen.getByLabelText(field(t('auth.login_label')))).toBeVisible();
		await expect.element(screen.getByLabelText(field(t('auth.password')))).toHaveAttribute('type', 'password');
		await expect.element(screen.getByRole('button', { name: t('auth.sign_in') })).toBeVisible();
	});

	it('posts the login and shows wrong credentials in words', async () => {
		const fetch = failWith(401, 'auth.invalid_credentials');
		const screen = await setup();
		await screen.getByLabelText(field(t('auth.login_label'))).fill('0812');
		await screen.getByLabelText(field(t('auth.password'))).fill('salah123');
		await screen.getByRole('button', { name: t('auth.sign_in') }).click();
		await expect.element(screen.getByText(t('auth.wrong_login'))).toBeVisible();
		const [url, init] = fetch.mock.calls[0] as unknown as [string, RequestInit];
		expect(url).toBe('/api/v1/auth/login');
		expect(JSON.parse(String(init.body))).toEqual({ login: '0812', password: 'salah123' });
	});

	it('translates other error codes', async () => {
		failWith(429, 'auth.rate_limited');
		const screen = await setup();
		await screen.getByLabelText(field(t('auth.login_label'))).fill('0812');
		await screen.getByLabelText(field(t('auth.password'))).fill('rahasia123');
		await screen.getByRole('button', { name: t('auth.sign_in') }).click();
		await expect.element(screen.getByText(t('errors.auth.rate_limited'))).toBeVisible();
	});
});
