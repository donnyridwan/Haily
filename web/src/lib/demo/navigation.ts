/** Demo build only: `$app/navigation` with `goto('/path')` turned into hash routes. */
import { goto as kitGoto } from '$app/navigation';
export * from '$app/navigation';

export const goto: typeof kitGoto = (url, opts) =>
	kitGoto(typeof url === 'string' && url.startsWith('/') ? `#${url}` : url, opts);
