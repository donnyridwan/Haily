/**
 * Android app (Capacitor) support. In the browser none of this runs.
 *
 * The app keeps the business server address and the sign-in token natively
 * (Haily plugin), calls the API on that server with a Bearer token, and asks the
 * server for a newer web bundle on every start (live update, @capgo/capacitor-updater).
 */
import { reactive } from 'vue';
import { get, setApiBase, setBearer } from '#lib/api/client.js';

type HailyPlugin = {
	getSession(): Promise<{ server: string | null; token: string | null; versionCode: number; versionName: string }>;
	setSession(o: { server: string | null; token: string | null }): Promise<void>;
	getPosition(o?: { timeout?: number }): Promise<{ lat: number; lng: number; accuracy: number; mock: boolean }>;
};
type UpdaterPlugin = {
	notifyAppReady(): Promise<unknown>;
	current(): Promise<{ bundle: { id: string; version: string }; native: string }>;
	download(o: { url: string; version: string; checksum?: string }): Promise<{ id: string; version: string }>;
	next(o: { id: string }): Promise<unknown>;
};
export type Manifest = { version: string; sha256: string; min_apk_version: number; bundle_url: string; apk_url: string | null };

export function isApp(): boolean {
	const cap = (globalThis as { Capacitor?: { isNativePlatform?: () => boolean } }).Capacitor;
	return !!cap?.isNativePlatform?.();
}

let plugins: Promise<{ haily: HailyPlugin; updater: UpdaterPlugin }> | null = null;
function load() {
	plugins ??= import('@capacitor/core').then(({ registerPlugin }) => ({
		haily: registerPlugin<HailyPlugin>('Haily'),
		updater: registerPlugin<UpdaterPlugin>('CapacitorUpdater')
	}));
	return plugins;
}

/** Normalise what a person typed or scanned into `https://host[:port]`, or null. */
export function serverFromInput(input: string): { server: string; invite: string | null } | null {
	let text = input.trim();
	if (!text) return null;
	if (!/^https?:\/\//i.test(text)) text = `https://${text}`;
	try {
		const u = new URL(text);
		if (!u.hostname.includes('.') && u.hostname !== 'localhost') return null;
		const invite = /^\/[ir]\/[^/]+$/.test(u.pathname) ? u.pathname : null;
		return { server: u.origin, invite };
	} catch {
		return null;
	}
}

class AppState {
	server: string | null = null;
	versionCode = 0;
	/** Set when the server needs a newer APK; holds the download URL. */
	apkUpdate: string | null = null;

	/** Read the saved server and token. Call once at start-up, before any API call. */
	async boot() {
		const { haily, updater } = await load();
		updater.notifyAppReady().catch(() => {});
		const s = await haily.getSession();
		this.versionCode = s.versionCode;
		this.connect(s.server, s.token);
		if (s.server) this.checkUpdate();
	}

	connect(server: string | null, token: string | null) {
		this.server = server;
		setApiBase(server ?? '');
		setBearer(token);
	}

	async save(server: string | null, token: string | null) {
		const { haily } = await load();
		await haily.setSession({ server, token });
		this.connect(server, token);
	}

	/** Download a newer web bundle (used on the next start) and flag an outdated APK. */
	async checkUpdate() {
		if (!this.server) return;
		try {
			const { updater } = await load();
			const m = await get<Manifest>('/app/manifest');
			if (m.min_apk_version > this.versionCode && m.apk_url) this.apkUpdate = this.server + m.apk_url;
			const current = await updater.current();
			if (current.bundle.version !== m.version) {
				const b = await updater.download({ url: this.server + m.bundle_url, version: m.version, checksum: m.sha256 });
				await updater.next({ id: b.id });
			}
		} catch {
			// offline or an old server without a manifest: keep the current bundle
		}
	}

	async position(timeout = 20000) {
		const { haily } = await load();
		return haily.getPosition({ timeout });
	}
}

export const app = reactive(new AppState());
