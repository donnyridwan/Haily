/** Notifications for the bell: loaded on start and every minute while the app is open. */
import { reactive } from 'vue';
import { get, post } from '#lib/api/client.js';
import { formatDate, formatMonth } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';

export type Notification = {
	id: number;
	kind: string;
	data: Record<string, unknown>;
	link: string | null;
	created_at: string;
	read_at: string | null;
};

class Notifications {
	rows: Notification[] = [];
	unread = 0;
	timer: ReturnType<typeof setInterval> | null = null;

	async load() {
		try {
			const r = await get<{ rows: Notification[]; unread: number }>('/notifications');
			this.rows = r.rows;
			this.unread = r.unread;
		} catch {
			// offline or signed out: keep what we have
		}
	}

	start() {
		this.load();
		this.timer ??= setInterval(() => this.load(), 60_000);
	}

	stop() {
		if (this.timer) clearInterval(this.timer);
		this.timer = null;
		this.rows = [];
		this.unread = 0;
	}

	async read(ids?: number[]) {
		await post('/notifications/read', ids ? { ids } : {}).catch(() => {});
		await this.load();
	}
}

export const notifications = reactive(new Notifications());

/** Translated title/sub for a notification; data values are formatted first. */
export function describe(n: Notification): { title: string; sub: string } {
	const d = n.data as Record<string, string | number | boolean | string[] | undefined>;
	const p: Record<string, string | number> = {};
	for (const [k, v] of Object.entries(d)) if (typeof v === 'string' || typeof v === 'number') p[k] = v;
	if (typeof d.kind === 'string') p.kind = t(`request_kind.${d.kind}`);
	if (typeof d.date === 'string') p.date = formatDate(d.date);
	if (typeof d.start_date === 'string') p.start_date = formatDate(d.start_date);
	if (typeof d.year === 'number' && typeof d.month === 'number') p.month = formatMonth(d.year, d.month);
	if (Array.isArray(d.flags)) p.flags = d.flags.map((f) => t(`flag.${f}`)).join(', ');
	if (typeof d.action === 'string') p.action = t(`notif.action_${d.action}`);
	const title = t(`notif.${n.kind}.title`, p);
	const subKey = `notif.${n.kind}.sub`;
	const sub = t(subKey, p);
	return { title: title.startsWith('notif.') ? n.kind : title, sub: sub === subKey ? '' : sub };
}
