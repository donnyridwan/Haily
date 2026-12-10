import { describe, expect, it } from 'vitest';
import { serverFromInput } from './native.svelte.js';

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
