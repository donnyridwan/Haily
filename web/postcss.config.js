// oklch() colours from frappe-ui get an rgb() fallback first, for WebView < 111.
export default {
	plugins: {
		tailwindcss: {},
		'@csstools/postcss-oklab-function': { preserve: true },
		autoprefixer: {}
	}
};
