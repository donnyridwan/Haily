import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { createRawSnippet } from 'svelte';
import Button from './Button.svelte';

const label = (text: string) => createRawSnippet(() => ({ render: () => `<span>${text}</span>` }));

describe('Button', () => {
	it('renders a button and handles clicks', async () => {
		const onclick = vi.fn();
		await render(Button, { children: label('Simpan'), onclick });
		const button = page.getByRole('button', { name: 'Simpan' });
		await button.click();
		expect(onclick).toHaveBeenCalledOnce();
	});

	it('renders a link when given href', async () => {
		await render(Button, { children: label('Lanjut'), href: '/setup' });
		await expect.element(page.getByRole('link', { name: 'Lanjut' })).toHaveAttribute('href', '/setup');
	});

	it('has the Figma heights per size', async () => {
		for (const [size, height] of [
			['sm', 28],
			['md', 32],
			['lg', 44]
		] as const) {
			const { container, unmount } = await render(Button, { children: label('X'), size });
			expect((container.querySelector('button') as HTMLElement).offsetHeight).toBe(height);
			await unmount();
		}
	});

	it('does not fire when disabled', async () => {
		const onclick = vi.fn();
		await render(Button, { children: label('Hapus'), disabled: true, onclick });
		await expect.element(page.getByRole('button', { name: 'Hapus' })).toBeDisabled();
		expect(onclick).not.toHaveBeenCalled();
	});
});
