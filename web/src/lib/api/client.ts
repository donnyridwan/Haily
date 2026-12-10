/**
 * Tiny fetch wrapper for `/api/v1`. Errors come back as `{ error: { code, field } }`;
 * the code is kept so the UI can translate it with `tError`.
 * Requests that change data carry the `x-haily-csrf` header (cookie sessions need it).
 */

export class ApiError extends Error {
	constructor(
		readonly status: number,
		readonly code: string,
		readonly field?: string
	) {
		super(code);
	}
}

/** Bearer token for the Android app (the web uses the session cookie). */
let bearer: string | null = null;
export function setBearer(token: string | null) {
	bearer = token;
}

/** Business server for the Android app; empty in the browser (same origin). */
let base = '';
export function setApiBase(url: string) {
	base = url.replace(/\/+$/, '');
}

export async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
	const method = (init.method ?? 'GET').toUpperCase();
	const headers: Record<string, string> = { Accept: 'application/json', ...(init.headers as Record<string, string>) };
	if (method !== 'GET') headers['x-haily-csrf'] = '1';
	if (bearer) headers.Authorization = `Bearer ${bearer}`;
	let res: Response;
	try {
		res = await fetch(`${base}/api/v1${path}`, { credentials: base ? 'omit' : 'same-origin', ...init, method, headers });
	} catch {
		throw new ApiError(0, 'network');
	}
	const body = await res.json().catch(() => null);
	if (!res.ok) {
		const code = body?.error?.code;
		throw new ApiError(res.status, typeof code === 'string' ? code : 'unknown', body?.error?.field);
	}
	return body as T;
}

const json = (method: string, body: unknown): RequestInit => ({
	method,
	headers: { 'Content-Type': 'application/json' },
	body: JSON.stringify(body ?? {})
});

export const get = <T>(path: string) => api<T>(path);
export const post = <T>(path: string, body?: unknown) => api<T>(path, json('POST', body));
export const patch = <T>(path: string, body: unknown) => api<T>(path, json('PATCH', body));
export const put = <T>(path: string, body: unknown) => api<T>(path, json('PUT', body));
export const del = <T>(path: string) => api<T>(path, { method: 'DELETE' });

/** Multipart form (files). `fields` values that are null/undefined are skipped. */
export function upload<T>(path: string, fields: Record<string, string | number | boolean | Blob | null | undefined>) {
	const form = new FormData();
	for (const [k, v] of Object.entries(fields)) {
		if (v === null || v === undefined) continue;
		if (v instanceof File) form.append(k, v, v.name);
		else if (v instanceof Blob) form.append(k, v, `${k}.jpg`);
		else form.append(k, String(v));
	}
	return api<T>(path, { method: 'POST', body: form });
}

/** Query string from an object, skipping empty values. */
export function qs(params: Record<string, string | number | boolean | null | undefined>): string {
	const p = new URLSearchParams();
	for (const [k, v] of Object.entries(params)) if (v !== null && v !== undefined && v !== '') p.set(k, String(v));
	const s = p.toString();
	return s ? `?${s}` : '';
}

export type Health = { status: 'ok'; version: string };
