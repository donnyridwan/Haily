/** Short text for pending requests on the home inbox card. */
import { t } from '#lib/i18n/index.svelte.js';
import { requestTitle as title } from '#lib/requests/logic.js';
import type { RequestRow } from './types.js';

/** "Cuti tahunan · 22–24 Des", "Reimbursement transportasi · Rp120.000" (shared with the Requests screen). */
export const requestTitle = (r: RequestRow): string => title(r);

/** `lembur Budi Santoso` for the "+2 more" footer. */
export function requestShort(r: RequestRow): string {
	return t('home.request_short', { kind: t(`request_kind.${r.kind}`).toLowerCase(), name: r.employee_name });
}
