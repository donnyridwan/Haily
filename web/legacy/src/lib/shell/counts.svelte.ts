/** Pending request count for the sidebar badge; refreshed with the notifications. */
import { get } from '#lib/api/client.js';

class Counts {
	pending = $state(0);
	async load() {
		try {
			const r = await get<{ pending: Record<string, number> }>('/requests?status=pending&limit=1');
			this.pending = Object.values(r.pending).reduce((a, b) => a + b, 0);
		} catch {
			// not an admin or offline
		}
	}
}

export const counts = new Counts();
