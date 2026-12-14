import { describe, expect, it, vi } from 'vitest';

const notifyAppReady = vi.fn(async () => ({}));
vi.mock('@capacitor/core', () => ({
	registerPlugin: (name: string) =>
		name === 'CapacitorUpdater'
			? { notifyAppReady, current: async () => ({ bundle: { id: 'b', version: '1' }, native: '1' }) }
			: { getSession: async () => ({ server: null, token: null, versionCode: 3, versionName: '1' }) }
}));

const { app, serverFromInput } = await import('./native.js');

describe('serverFromInput', () => {
	it('accepts addresses and invite links', () => {
		expect(serverFromInput('hris.tokomaju.id')).toEqual({ server: 'https://hris.tokomaju.id', invite: null });
		expect(serverFromInput(' https://hris.tokomaju.id/i/abc123 ')).toEqual({ server: 'https://hris.tokomaju.id', invite: '/i/abc123' });
		expect(serverFromInput('http://192.168.1.5:8080/')).toEqual({ server: 'http://192.168.1.5:8080', invite: null });
	});
	it('rejects junk', () => {
		expect(serverFromInput('')).toBeNull();
		expect(serverFromInput('hello')).toBeNull();
	});
});

describe('app start', () => {
	it('tells the live updater the new bundle works, so it is not rolled back', async () => {
		await app.boot();
		expect(notifyAppReady).toHaveBeenCalledTimes(1);
		expect(app.versionCode).toBe(3);
	});
});
