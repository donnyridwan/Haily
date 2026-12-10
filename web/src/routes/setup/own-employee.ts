/**
 * "I also clock in" (setup step 2): the owner's own employee record needs a
 * location, so it is made once the first location exists (step 3 or later).
 */
import { post } from '#lib/api/client.js';
import { t } from '#lib/i18n/index.svelte.js';
import { session } from '#lib/session.svelte.js';

const KEY = 'haily.setup.also_employee';

export function rememberAlsoEmployee(on: boolean) {
	try {
		if (on) localStorage.setItem(KEY, '1');
		else localStorage.removeItem(KEY);
	} catch {
		// storage unavailable: the record can still be added from Employees later
	}
}

function wanted(): boolean {
	try {
		return localStorage.getItem(KEY) === '1';
	} catch {
		return false;
	}
}

/** Create the owner's employee record at `locationId` if they asked for one and don't have it yet. */
export async function ensureOwnEmployee(locationId: number | null | undefined) {
	const user = session.user;
	if (!locationId || !user || user.employee_id || !wanted()) return;
	await post('/employees', { user_id: user.id, position: t('setup.owner_position'), location_id: locationId });
	rememberAlsoEmployee(false);
}
