/** Demo build only: `$app/state` whose `page.url` is the hash route (`#/me?x=1` → `/me?x=1`). */
import { page as kitPage } from '$app/state';
export * from '$app/state';

export const page = new Proxy(kitPage, {
	get(target, key) {
		if (key !== 'url') return Reflect.get(target, key);
		const url = target.url;
		return new URL(url.hash.slice(1) || '/', url.origin);
	}
});
