/**
 * Read-only demo (GitHub Pages build, see vite.config.ts): `/api/v1` is answered from
 * dummy data recorded by `tools/demo/record.mjs`, not by a server. Changes are refused
 * with `demo.readonly`, which the screens already show as an error toast.
 */
import { mount } from 'svelte';
import DemoBar from './DemoBar.svelte';
import { toast } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.svelte.js';
import fixtures from './fixtures.json';

type Recorded = { status: number; body: unknown };
type Fixtures = {
	roles: Record<string, Record<string, Recorded>>;
	files: Record<string, string>;
};

export type Role = 'admin' | 'employee';
const ROLE_KEY = 'haily.demo.role';
const API = '/api/v1';

export function role(): Role {
	return localStorage.getItem(ROLE_KEY) === 'employee' ? 'employee' : 'admin';
}

export function switchRole(next: Role) {
	localStorage.setItem(ROLE_KEY, next);
	location.hash = next === 'admin' ? '#/' : '#/me';
	location.reload();
}

const data = fixtures as Fixtures;

/** `/x?b=2&a=1` → `/x?a=1&b=2`, so recorded and requested queries compare equal. */
function key(path: string): string {
	const [p, q = ''] = path.split('?');
	const params = new URLSearchParams(q);
	params.sort();
	const s = params.toString();
	return s ? `${p}?${s}` : p;
}

function lookup<T>(table: Record<string, T>, path: string): T | undefined {
	return table[key(path)] ?? table[path.split('?')[0]];
}

function json(status: number, body: unknown) {
	return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
}

function answer(method: string, path: string): Response {
	if (method !== 'GET') return json(409, { error: { code: 'demo.readonly' } });
	// Only today's selfies are recorded; older records show one of them.
	const file = lookup(data.files, path) ?? (path.includes('/photo/') ? Object.values(data.files)[0] : undefined);
	if (file) return new Response(Uint8Array.from(atob(file.split(',')[1]), (c) => c.charCodeAt(0)));
	const hit = lookup(data.roles[role()], path);
	return hit ? json(hit.status, hit.body) : json(404, { error: { code: 'common.not_found' } });
}

/** API path (`/employees?x=1`) of a same-origin `/api/v1` URL, or null. */
function apiPath(url: string): string | null {
	const u = new URL(url, location.href);
	return u.origin === location.origin && u.pathname.startsWith(API) ? u.pathname.slice(API.length) + u.search : null;
}

/** In-app paths become hash routes; recorded images become data URLs. */
function rewrite(el: Element, name: string, value: string): string {
	if (name === 'href' && el instanceof HTMLAnchorElement && value.startsWith('/') && !value.startsWith(API)) return `#${value}`;
	if (name === 'src' && value.startsWith(API)) {
		const path = value.slice(API.length);
		return lookup(data.files, path) ?? (path.includes('/photo/') ? Object.values(data.files)[0] : value);
	}
	return value;
}

export function start() {
	const realFetch = window.fetch.bind(window);
	window.fetch = async (input, init) => {
		const url = input instanceof Request ? input.url : String(input);
		const path = apiPath(url);
		if (path === null) return realFetch(input, init);
		const method = (init?.method ?? (input instanceof Request ? input.method : 'GET')).toUpperCase();
		return answer(method, path);
	};

	const setAttribute = Element.prototype.setAttribute;
	Element.prototype.setAttribute = function (name: string, value: string) {
		setAttribute.call(this, name, rewrite(this, name, String(value)));
	};
	const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src')!;
	Object.defineProperty(HTMLImageElement.prototype, 'src', {
		...src,
		set(value: string) {
			src.set!.call(this, rewrite(this, 'src', String(value)));
		}
	});
	const href = Object.getOwnPropertyDescriptor(HTMLAnchorElement.prototype, 'href')!;
	Object.defineProperty(HTMLAnchorElement.prototype, 'href', {
		...href,
		set(value: string) {
			href.set!.call(this, rewrite(this, 'href', String(value)));
		}
	});
	// Links written straight into templates (`href="/employees"`) never pass the setters.
	const SEL = 'a[href^="/"], img[src^="/api/"]';
	const fixOne = (el: Element) => {
		const name = el instanceof HTMLImageElement ? 'src' : 'href';
		const value = el.getAttribute(name);
		const next = value === null ? null : rewrite(el, name, value);
		if (next !== null && next !== value) setAttribute.call(el, name, next);
	};
	const fix = (root: Element) => {
		if (root.matches(SEL)) fixOne(root);
		root.querySelectorAll(SEL).forEach(fixOne);
	};
	new MutationObserver((records) => {
		for (const r of records) {
			if (r.type === 'attributes') fixOne(r.target as Element);
			else r.addedNodes.forEach((n) => n instanceof Element && fix(n));
		}
	}).observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ['href', 'src'] });
	fix(document.documentElement);
	// Downloads (PDF, Excel, documents) need the real server.
	document.addEventListener(
		'click',
		(e) => {
			if (!(e.target instanceof Element) || !e.target.closest('a[href^="/api/"]')) return;
			e.preventDefault();
			toast.show(t('demo.no_download'), 'error');
		},
		true
	);

	mount(DemoBar, { target: document.body, props: { role: role(), onswitch: switchRole } });
}
