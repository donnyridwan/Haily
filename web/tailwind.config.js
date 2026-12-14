import preset, { content } from 'frappe-ui/tailwind';

/** @type {import('tailwindcss').Config} */
export default {
	presets: [preset],
	content: [...content, './index.html', './src/**/*.{vue,ts}'],
	theme: {
		extend: {
			// Numbers and codes: Inter with tabular digits (see style.css), not a fallback like Courier.
			fontFamily: { mono: ['InterVar', 'Inter', 'sans-serif'] },
			// frappe-ui only has numbered radii (rounded-0…9); the usual names map onto them.
			borderRadius: {
				sm: 'var(--radius-2)',
				DEFAULT: 'var(--radius-4)',
				md: 'var(--radius-4)',
				lg: 'var(--radius-6)',
				xl: 'var(--radius-7)'
			}
		}
	}
};
