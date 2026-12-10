/**
 * Tiny fetch wrapper for `/api/v1`. Errors come back as `{ error: { code } }`;
 * the code is kept so the UI can translate it with `tError`.
 */

export class ApiError extends Error {
	constructor(
		readonly status: number,
		readonly code: string
	) {
		super(code);
	}
}

export async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
	let res: Response;
	try {
		res = await fetch(`/api/v1${path}`, {
			credentials: 'same-origin',
			...init,
			headers: { Accept: 'application/json', ...(init.headers ?? {}) }
		});
	} catch {
		throw new ApiError(0, 'network');
	}
	const body = await res.json().catch(() => null);
	if (!res.ok) {
		const code = body?.error?.code;
		throw new ApiError(res.status, typeof code === 'string' ? code : 'unknown');
	}
	return body as T;
}

export type Health = { status: 'ok'; version: string };
