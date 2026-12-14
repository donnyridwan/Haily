/** Short-lived messages, shown by frappe-ui's toaster (mounted by FrappeUIProvider). */
import { toast as frappeToast } from 'frappe-ui';

export const toast = {
	show(text: string, tone: 'ok' | 'error' = 'ok') {
		if (tone === 'error') frappeToast.error(text);
		else frappeToast.success(text);
	}
};
