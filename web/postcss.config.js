// Old Android WebViews (before Chrome 111) know neither oklch() nor color-mix().
// - oklch() colours get an rgb() fallback (@csstools/postcss-oklab-function).
// - frappe-ui's colour utilities are `color-mix(in srgb, var(--token, fallback) calc(opacity), transparent)`;
//   colorMixFallback puts a plain `var(--token, fallback)` before each one (opacity modifiers are lost there).
const MIX = /^color-mix\(in srgb,\s*(var\(--[\w-]+,\s*[^()]*(?:\([^()]*\))?[^()]*\))\s+calc\(/;

const colorMixFallback = () => ({
	postcssPlugin: 'haily-color-mix-fallback',
	Declaration(decl) {
		if (decl.parent?.parent?.type === 'atrule' && decl.parent.parent.name === 'supports') return;
		const m = MIX.exec(decl.value);
		if (!m) return;
		const prev = decl.prev();
		if (prev?.type === 'decl' && prev.prop === decl.prop) return;
		decl.cloneBefore({ value: m[1] });
	}
});
colorMixFallback.postcss = true;

export default {
	plugins: [
		(await import('tailwindcss')).default(),
		(await import('@csstools/postcss-oklab-function')).default({ preserve: true }),
		colorMixFallback(),
		(await import('autoprefixer')).default()
	]
};
