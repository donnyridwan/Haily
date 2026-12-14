// Android WebView 90–92: frappe-ui's dropdowns (reka-ui) call these.
Array.prototype.at ??= function <T>(this: T[], i: number): T | undefined {
	const n = Math.trunc(i) || 0;
	return this[n < 0 ? this.length + n : n];
};
Object.hasOwn ??= (o: object, k: PropertyKey) => Object.prototype.hasOwnProperty.call(o, k);

import { createApp } from 'vue';
import App from './App.vue';
import { router } from './router.js';
import { i18n } from '#lib/i18n/index.js';
import { theme } from '#lib/theme/theme.js';
import './style.css';

i18n.init();
theme.init();
// Dead code outside the demo build, so the dummy data never ships with the real app.
if (__HAILY_DEMO__) (await import('#lib/demo/mock.js')).start();
createApp(App).use(router).mount('#app');
