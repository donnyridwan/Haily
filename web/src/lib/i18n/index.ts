/**
 * Minimal i18n: all UI text lives in id.json (default) and en.json.
 * `t('nav.home')` is reactive: components re-render when the locale changes.
 * Server errors arrive as codes (`common.not_found`) and are shown with `tError`.
 */
import { reactive } from 'vue';
import idBase from './id.json';
import enBase from './en.json';

export type Locale = 'id' | 'en';
export const LOCALES: readonly Locale[] = ['id', 'en'];
export const DEFAULT_LOCALE: Locale = 'id';
export const LOCALE_STORAGE_KEY = 'haily.locale';

type Messages = { [key: string]: string | Messages };

/** Screen strings live in `id/<area>.json` and `en/<area>.json`, under the key `<area>`. */
function withAreas(base: Messages, files: Record<string, { default: Messages }>): Messages {
	const out: Messages = { ...base };
	for (const [path, mod] of Object.entries(files)) {
		const area = path.slice(path.lastIndexOf('/') + 1, -'.json'.length);
		out[area] = mod.default;
	}
	return out;
}
const catalogs: Record<Locale, Messages> = {
	id: withAreas(idBase, import.meta.glob('./id/*.json', { eager: true })),
	en: withAreas(enBase, import.meta.glob('./en/*.json', { eager: true }))
};

export function isLocale(value: unknown): value is Locale {
	return value === 'id' || value === 'en';
}

/** Look up a dotted key in one catalog. */
export function lookup(messages: Messages, key: string): string | undefined {
	let node: string | Messages | undefined = messages;
	for (const part of key.split('.')) {
		if (node === undefined || typeof node === 'string') return undefined;
		node = node[part];
	}
	return typeof node === 'string' ? node : undefined;
}

/** Replace `{name}` placeholders. Unknown placeholders are left as they are. */
export function interpolate(text: string, params?: Record<string, string | number>): string {
	if (!params) return text;
	return text.replace(/\{(\w+)\}/g, (match, name: string) =>
		name in params ? String(params[name]) : match
	);
}

/** Pure translate for a given locale: falls back to Indonesian, then to the key itself. */
export function translate(
	locale: Locale,
	key: string,
	params?: Record<string, string | number>
): string {
	const text = lookup(catalogs[locale], key) ?? lookup(catalogs[DEFAULT_LOCALE], key) ?? key;
	return interpolate(text, params);
}

/** Flatten a catalog to its dotted keys (used by tests to keep id/en in sync). */
export function flattenKeys(messages: Messages, prefix = ''): string[] {
	return Object.entries(messages).flatMap(([k, v]) =>
		typeof v === 'string' ? [prefix + k] : flattenKeys(v, `${prefix}${k}.`)
	);
}

export const catalogsForTest = catalogs;

class I18nState {
	locale: Locale = DEFAULT_LOCALE;

	init() {
		if (typeof window === 'undefined') return;
		try {
			const saved = localStorage.getItem(LOCALE_STORAGE_KEY);
			if (isLocale(saved)) this.locale = saved;
		} catch {
			// storage unavailable: keep the default
		}
	}

	set(locale: Locale) {
		this.locale = locale;
		try {
			localStorage.setItem(LOCALE_STORAGE_KEY, locale);
		} catch {
			// storage unavailable: the choice lasts for this visit only
		}
	}
}

export const i18n = reactive(new I18nState());

export function t(key: string, params?: Record<string, string | number>): string {
	return translate(i18n.locale, key, params);
}

/** Translate a server error code such as `common.not_found`. */
export function tError(code: string | undefined | null): string {
	if (!code) return t('errors.unknown');
	const key = `errors.${code}`;
	const text = t(key);
	return text === key ? t('errors.unknown') : text;
}

// ---- Formatting -----------------------------------------------------------

const NUMBER_LOCALE: Record<Locale, string> = { id: 'id-ID', en: 'en-US' };

/** Rupiah from an integer amount. ID: `Rp4.350.000`, EN: `Rp4,350,000`. */
export function formatRupiah(amount: number, locale: Locale = i18n.locale): string {
	const digits = new Intl.NumberFormat(NUMBER_LOCALE[locale], {
		maximumFractionDigits: 0
	}).format(Math.abs(Math.trunc(amount)));
	return `${amount < 0 ? '-' : ''}Rp${digits}`;
}

/** 24-hour clock in the business time zone. ID: `08.00`, EN: `08:00`. */
export function formatTime(date: Date, timeZone: string, locale: Locale = i18n.locale): string {
	const parts = new Intl.DateTimeFormat('en-GB', {
		hour: '2-digit',
		minute: '2-digit',
		hourCycle: 'h23',
		timeZone
	}).formatToParts(date);
	const hour = parts.find((p) => p.type === 'hour')?.value ?? '00';
	const minute = parts.find((p) => p.type === 'minute')?.value ?? '00';
	return `${hour}${locale === 'id' ? '.' : ':'}${minute}`;
}

/** Long date in the business time zone. ID: `Rabu, 10 Desember 2026`, EN: `Wednesday, 10 December 2026`. */
export function formatDateLong(date: Date, timeZone: string, locale: Locale = i18n.locale): string {
	return new Intl.DateTimeFormat(locale === 'id' ? 'id-ID' : 'en-GB', {
		weekday: 'long',
		day: 'numeric',
		month: 'long',
		year: 'numeric',
		timeZone
	}).format(date);
}
