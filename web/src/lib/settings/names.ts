/** Display names for built-in rows: their names come from i18n, custom rows carry their own. */
import { t } from '#lib/i18n/index.svelte.js';
import type { Category, LeaveType } from './types.js';

export function leaveTypeName(lt: Pick<LeaveType, 'code' | 'name'>): string {
	return lt.code ? t(`settings.leave_code.${lt.code}`) : lt.name;
}

export function categoryName(c: Pick<Category, 'code' | 'name'>): string {
	return c.code ? t(`settings.category_code.${c.code}`) : c.name;
}
