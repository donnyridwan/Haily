// Load test: N employees clock in (selfie + GPS) spread over D seconds against a
// fresh server, then report latency percentiles. Target from the technical design:
// 100 clock-ins in 5 minutes with p95 < 1 s on the minimum server (1 core, 1 GB).
//
//   HAILY_DATA_DIR=$(mktemp -d) HAILY_PORT=8190 ./server/target/release/haily &
//   node tools/loadtest/clockin.mjs --base http://127.0.0.1:8190 --n 100 --seconds 300
//
// Use --seconds 0 to fire every clock-in at once (worst case burst).
import { readFileSync } from 'node:fs';

const arg = (name, def) => {
	const i = process.argv.indexOf(`--${name}`);
	return i > 0 ? process.argv[i + 1] : def;
};
const BASE = arg('base', 'http://127.0.0.1:8190');
const N = Number(arg('n', 100));
const SECONDS = Number(arg('seconds', 300));
const selfie = readFileSync(new URL('./selfie.jpg', import.meta.url));
const LAT = -6.2;
const LNG = 106.816;

async function call(method, path, { body, token, cookie, form } = {}) {
	const headers = { 'x-haily-csrf': '1' };
	if (token) headers.authorization = `Bearer ${token}`;
	if (cookie) headers.cookie = cookie;
	if (body) headers['content-type'] = 'application/json';
	const res = await fetch(`${BASE}/api/v1${path}`, { method, headers, body: form ?? (body ? JSON.stringify(body) : undefined) });
	const text = await res.text();
	if (!res.ok) throw new Error(`${method} ${path} -> ${res.status} ${text}`);
	return { json: text ? JSON.parse(text) : null, res };
}

const admin = await call('POST', '/setup', {
	body: { business_name: 'Uji Beban', admin_name: 'Admin', login: 'admin@uji.id', password: 'rahasia123', client: 'app' }
});
const token = admin.json.token;
const loc = await call('POST', '/settings/locations', { token, body: { name: 'Pusat', lat: LAT, lng: LNG, radius_m: 100 } });
const locationId = loc.json.id;

console.log(`creating ${N} employees…`);
const tokens = [];
for (let i = 0; i < N; i++) {
	const e = await call('POST', '/employees', {
		token,
		body: { name: `Karyawan ${i + 1}`, phone: `0812${String(10000000 + i)}`, position: 'Staf', location_id: locationId, employment_type: 'permanent', join_date: '2026-01-05' }
	});
	const t = e.json.invite.path.replace('/i/', '');
	const s = await call('POST', `/links/${t}`, { body: { password: 'karyawan123', client: 'app' } });
	tokens.push(s.json.token);
}

console.log(`clocking in ${N} employees over ${SECONDS}s…`);
const times = [];
let failed = 0;
const started = Date.now();
await Promise.all(
	tokens.map(async (tk, i) => {
		const delay = SECONDS > 0 ? (i / N) * SECONDS * 1000 : 0;
		await new Promise((r) => setTimeout(r, delay));
		const form = new FormData();
		form.set('action', 'in');
		form.set('lat', String(LAT + (Math.random() - 0.5) * 0.0004));
		form.set('lng', String(LNG + (Math.random() - 0.5) * 0.0004));
		form.set('accuracy', '12');
		form.set('mock', 'false');
		form.set('file', new Blob([selfie], { type: 'image/jpeg' }), 'selfie.jpg');
		const t0 = performance.now();
		try {
			await call('POST', '/me/clock', { token: tk, form });
			times.push(performance.now() - t0);
		} catch (e) {
			failed++;
			console.error(String(e).slice(0, 200));
		}
	})
);
times.sort((a, b) => a - b);
const pct = (p) => times[Math.min(times.length - 1, Math.ceil((p / 100) * times.length) - 1)] ?? NaN;
const result = {
	clock_ins: times.length,
	failed,
	wall_seconds: Math.round((Date.now() - started) / 1000),
	p50_ms: Math.round(pct(50)),
	p95_ms: Math.round(pct(95)),
	max_ms: Math.round(times.at(-1) ?? NaN)
};
console.log(JSON.stringify(result));
process.exit(failed === 0 && result.p95_ms < 1000 ? 0 : 1);
