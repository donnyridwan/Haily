import { describe, expect, it, vi } from 'vitest';

vi.mock('vue-router', async (orig) => ({ ...(await orig<typeof import('vue-router')>()), createWebHistory: () => ({}) as never, createRouter: () => ({}) as never }));
(globalThis as Record<string, unknown>).__HAILY_DEMO__ = false;

describe('routes', () => {
	it('every URL has its page file', async () => {
		const { routes } = await import('./router.js');
		const all = routes.flatMap((r) => [r, ...(r.children ?? [])]);
		expect(all.filter((r) => !('redirect' in r) && typeof r.component !== 'function')).toEqual([]);
		expect(all.map((r) => r.path)).toContain('/me/requests/:id');
	});
});
