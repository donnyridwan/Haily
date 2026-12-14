/** Load JSON from the API into refs; reloads when the path changes. `null` path = wait. */
import { ref, toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue';
import { ApiError, get } from './client.js';

export function useGet<T>(path: MaybeRefOrGetter<string | null>) {
	const data = ref<T | null>(null) as Ref<T | null>;
	/** Server error code (show it with `tError`), or null. */
	const error = ref<string | null>(null);
	const loading = ref(false);
	let seq = 0;

	async function reload() {
		const p = toValue(path);
		if (p === null) return;
		const mine = ++seq;
		loading.value = true;
		try {
			const value = await get<T>(p);
			if (mine === seq) (data.value = value), (error.value = null);
		} catch (e) {
			if (mine === seq) error.value = e instanceof ApiError ? e.code : 'unknown';
		} finally {
			if (mine === seq) loading.value = false;
		}
	}

	watch(() => toValue(path), reload, { immediate: true });
	return { data, error, loading, reload };
}
