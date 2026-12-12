/** The signed-in user, their business and setup progress (from `GET /session`). */
import { get, post } from '#lib/api/client.js';
import { i18n, isLocale } from '#lib/i18n/index.svelte.js';
import { theme, isThemePreference } from '#lib/theme/theme.svelte.js';
import { app, isApp } from '#lib/app/native.svelte.js';

export type SetupStep = { key: string; state: 'todo' | 'done' | 'skipped' };
export type SessionInfo = {
	user: {
		id: number;
		name: string;
		phone: string | null;
		email: string | null;
		is_admin: boolean;
		is_owner: boolean;
		locale: string | null;
		theme: string;
		employee_id: number | null;
	};
	business: {
		name: string;
		logo_url: string | null;
		timezone: string;
		locale: string;
		location_count: number;
		require_selfie: boolean;
		validate_location: boolean;
	};
	setup: { done: number; total: number; complete: boolean; steps: SetupStep[] };
	token?: string;
};

export type PublicInfo = { needs_setup: boolean; name: string | null; logo_url: string | null; locale: string; version: string };

const MODE_KEY = 'haily.mode';

/** Sign-in requests from the Android app ask for a Bearer token instead of a cookie. */
export function clientField(): { client?: 'app' } {
	return isApp() ? { client: 'app' } : {};
}

class Session {
	info = $state<SessionInfo | null>(null);
	pub = $state<PublicInfo | null>(null);
	/** Admins who are also employees can switch to "My account". */
	mode = $state<'business' | 'personal'>('business');
	loaded = $state(false);

	get user() {
		return this.info?.user ?? null;
	}
	get tz() {
		return this.info?.business.timezone ?? 'Asia/Jakarta';
	}
	/** Admin who switched to "My account". */
	get isPersonal() {
		return this.mode === 'personal';
	}
	get isAdminView() {
		return !!this.info?.user.is_admin && (this.mode === 'business' || !this.info.user.employee_id);
	}

	apply(info: SessionInfo) {
		this.info = info;
		const locale = info.user.locale ?? info.business.locale;
		if (isLocale(locale)) i18n.set(locale);
		if (isThemePreference(info.user.theme)) theme.set(info.user.theme);
		const saved = typeof localStorage !== 'undefined' ? localStorage.getItem(MODE_KEY) : null;
		this.mode = info.user.is_admin ? (saved === 'personal' && info.user.employee_id ? 'personal' : 'business') : 'personal';
	}

	async load() {
		if (isApp()) {
			await app.boot().catch(() => {});
			if (!app.server) {
				this.loaded = true;
				return;
			}
		}
		try {
			this.pub = await get<PublicInfo>('/public/info');
			if (!this.pub.needs_setup) this.apply(await get<SessionInfo>('/session'));
		} catch {
			this.info = null;
		}
		this.loaded = true;
	}

	async refresh() {
		this.apply(await get<SessionInfo>('/session'));
	}

	setMode(mode: 'business' | 'personal') {
		this.mode = mode;
		try {
			localStorage.setItem(MODE_KEY, mode);
		} catch {
			// storage unavailable
		}
	}

	/** After sign-in, invite or setup: keep the app token and apply the session. */
	async signedIn(info: SessionInfo) {
		if (isApp() && info.token) await app.save(app.server, info.token);
		this.apply(info);
	}

	async logout() {
		await post('/auth/logout').catch(() => {});
		if (isApp()) await app.save(app.server, null);
		this.info = null;
	}
}

export const session = new Session();

/** Initials for avatars: "Sari Dewi" -> "SD". */
export function initials(name: string | null | undefined): string {
	const parts = (name ?? '').trim().split(/\s+/).filter(Boolean);
	// First letters of the first two words, as in Figma ("Toko Maju Jaya" → TM).
	return ((parts[0]?.[0] ?? '') + (parts[1]?.[0] ?? '')).toUpperCase() || '?';
}
