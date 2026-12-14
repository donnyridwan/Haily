// Records the dummy data for the GitHub Pages demo (web/src/lib/demo/fixtures.json).
//
// It fills a fresh HAILY server with a made-up shop through the real API, adjusts
// clock-in times in the database so the day looks like a normal morning, then opens
// every screen as the owner and as one employee and saves each /api/v1 answer.
//
//   cd web && npm run build && cd ../server
//   HAILY_DATA_DIR=/tmp/haily-demo HAILY_PORT=8090 cargo run    # empty data dir
//   node tools/demo/record.mjs http://127.0.0.1:8090 /tmp/haily-demo
//
// Run it again whenever the API changes shape; the demo shows the day it was recorded.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';

const [BASE, DATA_DIR] = process.argv.slice(2);
if (!BASE || !DATA_DIR) throw new Error('usage: node tools/demo/record.mjs <server url> <data dir>');
const ROOT = path.resolve(import.meta.dirname, '../..');
const OUT = path.join(ROOT, 'web/src/lib/demo/fixtures.json');
const { chromium } = createRequire(path.join(ROOT, 'web/package.json'))('playwright');
const API = `${BASE}/api/v1`;
const PASSWORD = 'demo12345';
const OWNER = { name: 'Hendra Wijaya', login: '081211112222' };

// ---- API helpers -------------------------------------------------------------

async function call(token, method, p, body, form) {
	const headers = { 'x-haily-csrf': '1' };
	if (token) headers.authorization = `Bearer ${token}`;
	let payload;
	if (form) payload = form;
	else if (body !== undefined) {
		headers['content-type'] = 'application/json';
		payload = JSON.stringify(body);
	}
	const res = await fetch(API + p, { method, headers, body: payload });
	const text = await res.text();
	if (!res.ok) throw new Error(`${method} ${p} → ${res.status} ${text}`);
	return text ? JSON.parse(text) : null;
}
const get = (t, p) => call(t, 'GET', p);
const post = (t, p, b = {}) => call(t, 'POST', p, b);
const put = (t, p, b) => call(t, 'PUT', p, b);
function multipart(t, p, fields, file) {
	const f = new FormData();
	for (const [k, v] of Object.entries(fields)) if (v !== undefined) f.append(k, String(v));
	if (file) f.append('file', new Blob([file.bytes], { type: file.type }), file.name);
	return call(t, 'POST', p, undefined, f);
}

// ---- Dates in the business time zone (WIB, UTC+7) ------------------------------

const WIB = 7 * 60;
const wibNow = new Date(Date.now() + WIB * 60_000);
const iso = (d) => d.toISOString().slice(0, 10);
const TODAY = iso(wibNow);
const day = (offset) => iso(new Date(wibNow.getTime() + offset * 86_400_000));
const weekday = (date) => new Date(`${date}T00:00:00Z`).getUTCDay(); // 0 = Sunday
/** UTC timestamp for a WIB wall-clock time on `date`. */
const at = (date, min) => new Date(Date.parse(`${date}T00:00:00Z`) + (min - WIB) * 60_000).toISOString().replace('.000', '');
const monthBefore = (() => {
	const d = new Date(wibNow);
	d.setUTCDate(1);
	d.setUTCMonth(d.getUTCMonth() - 1);
	return { year: d.getUTCFullYear(), month: d.getUTCMonth() + 1 };
})();

// ---- Pictures ----------------------------------------------------------------

const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH || '/opt/pw-browsers/chromium' });

/** A plain "selfie": a person silhouette on a soft background, as JPEG. */
async function selfie(hue) {
	const page = await browser.newPage({ viewport: { width: 360, height: 480 } });
	await page.setContent(`<body style="margin:0"><svg width="360" height="480" viewBox="0 0 360 480">
		<rect width="360" height="480" fill="hsl(${hue} 35% 86%)"/>
		<circle cx="180" cy="190" r="78" fill="hsl(${hue} 20% 42%)"/>
		<path d="M40 480c0-90 62-150 140-150s140 60 140 150z" fill="hsl(${hue} 20% 42%)"/></svg></body>`);
	const bytes = await page.screenshot({ type: 'jpeg', quality: 80 });
	await page.close();
	return { bytes, type: 'image/jpeg', name: 'selfie.jpg' };
}

async function receipt() {
	const page = await browser.newPage({ viewport: { width: 300, height: 420 } });
	await page.setContent(`<body style="margin:0;padding:24px;font:14px monospace;background:#fdfdf8">
		<b>SPBU 34-171</b><br>Jl. Raya Bekasi KM 18<br><br>Pertalite 12 L<br>Rp120.000<br><br>Tunai<br>${TODAY}</body>`);
	const bytes = await page.screenshot({ type: 'jpeg', quality: 80 });
	await page.close();
	return { bytes, type: 'image/jpeg', name: 'nota.jpg' };
}

// A one-page PDF, enough for the document list.
const PDF = {
	bytes: Buffer.from('%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj 2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj 3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n'),
	type: 'application/pdf',
	name: 'kontrak.pdf'
};

// ---- Seed ----------------------------------------------------------------------

const owner = (
	await post(null, '/setup', {
		business_name: 'Toko Maju Jaya',
		timezone: 'Asia/Jakarta',
		locale: 'id',
		admin_name: OWNER.name,
		login: OWNER.login,
		password: PASSWORD,
		client: 'app'
	})
).token;

async function location(name, address, lat, lng) {
	const { id } = await post(owner, '/settings/locations', { name, address, lat, lng, radius_m: 100 });
	return { id, lat, lng };
}
const pusat = await location('Toko Pusat', 'Jl. Merdeka No. 12, Bandung', -6.9175, 107.6191);
const timur = await location('Cabang Timur', 'Jl. Soekarno-Hatta No. 410, Bandung', -6.9389, 107.6625);
// Shops open Monday to Saturday, 08.00–17.00.
await put(owner, '/settings/work-hours', [1, 2, 3, 4, 5, 6, 7].map((weekday) => ({ weekday, is_workday: weekday !== 7, start_min: 480, end_min: 1020 })));
const pagi = await post(owner, '/shifts', { name: 'Pagi', start_min: 480, end_min: 1020 });
const siang = await post(owner, '/shifts', { name: 'Siang', start_min: 780, end_min: 1320 });

const PEOPLE = [
	{ key: 'rina', name: 'Rina Wulandari', position: 'Kasir', loc: pusat, type: 'permanent', join: '2023-03-01', hue: 20 },
	{ key: 'agus', name: 'Agus Pratama', position: 'Kepala Toko', loc: pusat, type: 'permanent', join: '2021-07-12', hue: 200 },
	{ key: 'nur', name: 'Nur Aisyah', position: 'Kasir', loc: pusat, type: 'contract', join: '2026-01-05', hue: 320 },
	{ key: 'bayu', name: 'Bayu Firmansyah', position: 'Staf Gudang', loc: pusat, type: 'permanent', join: '2024-02-19', hue: 110 },
	{ key: 'dewi', name: 'Dewi Lestari', position: 'Admin Keuangan', loc: pusat, type: 'permanent', join: '2022-10-03', hue: 270 },
	{ key: 'fajar', name: 'Fajar Nugroho', position: 'Kurir', loc: timur, type: 'daily', join: '2025-08-11', hue: 40 },
	{ key: 'maya', name: 'Maya Putri', position: 'Kasir', loc: timur, type: 'contract', join: '2026-04-06', hue: 350 },
	{ key: 'lukman', name: 'Lukman Hakim', position: 'Staf Gudang', loc: timur, type: 'intern', join: '2026-09-01', hue: 160 }
];
const emp = {};
for (const [i, p] of PEOPLE.entries()) {
	const phone = `0813${20000000 + i * 1111111}`;
	const r = await post(owner, '/employees', {
		name: p.name,
		phone,
		position: p.position,
		location_id: p.loc.id,
		employment_type: p.type,
		join_date: p.join,
		bank_name: 'BCA',
		bank_account: `73${String(10000000 + i * 777777)}`,
		bank_holder: p.name
	});
	const token = r.invite.path.replace('/i/', '');
	const login = await post(null, `/links/${token}`, { password: PASSWORD, client: 'app' });
	emp[p.key] = { ...p, id: r.id, phone, token: login.token };
}
// One employee is not invited yet.
await post(owner, '/employees', { name: 'Sinta Maharani', phone: '081377001122', position: 'Kasir', location_id: timur.id, employment_type: 'daily', join_date: day(-2) });

await multipart(owner, `/employees/${emp.nur.id}/documents`, { doc_type: 'contract', contract_start: '2026-01-05', contract_end: day(20) }, PDF);
await multipart(owner, `/employees/${emp.maya.id}/documents`, { doc_type: 'contract', contract_start: '2026-04-06', contract_end: '2027-04-05' }, PDF);
await multipart(owner, `/employees/${emp.rina.id}/documents`, { doc_type: 'id_card' }, { ...PDF, name: 'ktp-rina.pdf' });
await multipart(owner, `/employees/${emp.bayu.id}/warnings`, { level: 1, reason: 'Terlambat lebih dari 5 kali dalam sebulan.', issued_on: day(-20) });

// This week's schedule: Maya works the afternoon shift, everyone else mornings, Sunday off.
const week = await get(owner, '/schedule');
const cells = [];
for (const e of Object.values(emp))
	for (const d of week.dates) cells.push({ employee_id: e.id, work_date: d, value: weekday(d) === 0 ? 'off' : e.key === 'maya' ? siang.id : pagi.id });
await put(owner, '/schedule', { cells });

// Leave quota stays at the default; mark the setup checklist done.
for (const step of (await get(owner, '/session')).setup.steps) if (step.state === 'todo') await post(owner, `/setup/steps/${step.key}/done`);

// Requests: some waiting, some decided.
const types = await get(owner, '/leave-types');
const cats = await get(owner, '/reimbursement-categories');
const typeId = (code) => types.find((t) => t.code === code).id;
const req = (who, fields, file) => multipart(emp[who].token, '/me/requests', fields, file);
await req('rina', { kind: 'leave', leave_type_id: typeId('annual'), start_date: day(10), end_date: day(12), reason: 'Liburan keluarga ke Yogyakarta saat libur sekolah.' });
await req('nur', { kind: 'leave', leave_type_id: typeId('annual'), start_date: day(3), end_date: day(4), reason: 'Acara pernikahan kakak di Garut.' });
await req('fajar', { kind: 'reimbursement', category_id: cats[0].id, start_date: day(-1), amount: 120000, reason: 'Bensin antar barang ke pelanggan di Cimahi.' }, await receipt());
await req('bayu', { kind: 'overtime', start_date: day(1), start_time: '17:00', end_time: '20:00', reason: 'Bongkar muat stok akhir tahun.' });
const decided = [
	['agus', { kind: 'overtime', start_date: day(-3), start_time: '17:00', end_time: '19:30', reason: 'Stok opname bulanan.' }, 'approve'],
	['maya', { kind: 'permit', leave_type_id: typeId('sick'), start_date: day(-5), end_date: day(-5), reason: 'Demam, sudah ke dokter.' }, 'approve'],
	['rina', { kind: 'leave', leave_type_id: typeId('annual'), start_date: day(-30), end_date: day(-29), reason: 'Mengurus surat-surat di kampung.' }, 'approve'],
	['lukman', { kind: 'permit', leave_type_id: typeId('personal'), start_date: day(-2), end_date: day(-2), reason: 'Ujian kampus.' }, 'reject']
];
for (const [who, fields, decision] of decided) {
	const r = await req(who, fields);
	await post(owner, `/requests/${r.id}/${decision}`, decision === 'reject' ? { note: 'Hari itu stok datang, mohon tukar jadwal dengan Fajar.' } : {});
}

await multipart(owner, '/announcements', { title: 'Jadwal libur Natal dan Tahun Baru', body: 'Toko tutup 25 Desember dan 1 Januari. Tanggal 24 dan 31 Desember toko tutup lebih awal pukul 15.00.' });
await multipart(owner, '/announcements', { title: 'Seragam baru', body: 'Seragam baru bisa diambil di gudang mulai Senin. Ukuran sesuai data yang sudah dikirim.' });

// v1.1: holidays, probation, assets, company policies and surveys.
await post(owner, '/settings/holidays/fill', { year: Number(TODAY.slice(0, 4)) });
await call(owner, 'PATCH', `/employees/${emp.lukman.id}`, { probation_end: day(9) });
await post(owner, `/employees/${emp.rina.id}/assets`, { name: 'Seragam kasir · 2 stel', note: 'Ukuran M', handed_on: '2023-03-01' });
await post(owner, `/employees/${emp.rina.id}/assets`, { name: 'Kunci loker 14', handed_on: '2023-03-01' });
await post(owner, `/employees/${emp.agus.id}/assets`, { name: 'Laptop kantor', note: 'Lenovo ThinkPad, SN 8812', handed_on: '2024-05-02' });
const rules = await multipart(owner, '/policies', { title: 'Peraturan jam kerja', body: 'Jam kerja Senin–Sabtu pukul 08.00–17.00 dengan istirahat satu jam. Terlambat lebih dari 10 menit dicatat. Izin tidak masuk dikabari paling lambat pukul 07.00.' });
await multipart(owner, '/policies', { title: 'Seragam dan kerapian', body: 'Seragam dipakai setiap hari kerja. Rambut rapi dan kuku pendek untuk kasir.' });
await post(emp.rina.token, `/policies/${rules.id}/ack`);
await post(emp.agus.token, `/policies/${rules.id}/ack`);
const survey = await post(owner, '/surveys', {
	title: 'Ukuran seragam 2027',
	description: 'Bantu kami memesan seragam baru dengan ukuran yang pas.',
	anonymous: false,
	closes_on: day(10),
	questions: [
		{ kind: 'choice', prompt: 'Ukuran baju', options: ['S', 'M', 'L', 'XL'], required: true },
		{ kind: 'scale', prompt: 'Seberapa nyaman seragam yang sekarang?', required: true },
		{ kind: 'text', prompt: 'Saran lain', required: false }
	]
});
await post(owner, `/surveys/${survey.id}/open`);
const surveyQs = (await get(owner, `/surveys/${survey.id}`)).questions.map((q) => q.id);
for (const [who, size, score, note] of [['agus', 'L', '4', 'Bahan lebih adem.'], ['dewi', 'M', '3', ''], ['bayu', 'XL', '5', '']])
	await post(emp[who].token, `/surveys/${survey.id}/responses`, {
		answers: [{ question_id: surveyQs[0], value: size }, { question_id: surveyQs[1], value: score }, ...(note ? [{ question_id: surveyQs[2], value: note }] : [])]
	});

// Last month's payroll, published to employees.
const period = await post(owner, '/payroll/periods', monthBefore);
const SALARY = { rina: 3_600_000, agus: 5_200_000, nur: 3_400_000, bayu: 3_500_000, dewi: 4_800_000, fajar: 2_900_000, maya: 3_400_000, lukman: 1_800_000 };
for (const e of Object.values(emp))
	await put(owner, `/payroll/periods/${period.id}/items/${e.id}`, {
		base_salary: SALARY[e.key],
		allowances: [{ label: 'Uang makan', amount: 520_000 }, { label: 'Transport', amount: 300_000 }],
		deductions: e.type === 'intern' ? [] : [{ label: 'BPJS Kesehatan', amount: Math.round(SALARY[e.key] * 0.01) }]
	});
await post(owner, `/payroll/periods/${period.id}/publish`, { notify: true });

// Today: six people clock in with a selfie (Fajar outside his branch); times are set below.
const IN_TODAY = { rina: 472, agus: 465, nur: 478, bayu: 502, dewi: 476, fajar: 491 };
const photos = {};
for (const who of Object.keys(IN_TODAY)) {
	const e = emp[who];
	const far = who === 'fajar' ? 0.01 : 0.0002;
	await multipart(e.token, '/me/clock', { action: 'in', lat: e.loc.lat + far, lng: e.loc.lng, accuracy: 12 }, await selfie(e.hue));
}

// ---- Database touch-ups: a believable morning and two weeks of history --------------

const db = new DatabaseSync(path.join(DATA_DIR, 'haily.db'));
for (const [who, min] of Object.entries(IN_TODAY)) {
	const e = emp[who];
	const start = e.key === 'maya' ? 780 : 480;
	const late = Math.max(0, min - start - 10); // 10 minutes grace
	db.prepare('UPDATE attendance SET in_at = ?, late_minutes = ?, created_at = ?, updated_at = ? WHERE employee_id = ? AND work_date = ?').run(at(TODAY, min), late, at(TODAY, min), at(TODAY, min), e.id, TODAY);
	photos[who] = db.prepare('SELECT in_photo FROM attendance WHERE employee_id = ? AND work_date = ?').get(e.id, TODAY).in_photo;
}
const insert = db.prepare(`INSERT OR IGNORE INTO attendance (employee_id, work_date, sched_start_min, sched_end_min, in_at, in_photo, in_lat, in_lng,
	in_accuracy_m, in_distance_m, out_at, out_photo, out_lat, out_lng, out_accuracy_m, out_distance_m, late_minutes, created_at, updated_at)
	VALUES (?, ?, ?, ?, ?, ?, ?, ?, 10, 14, ?, ?, ?, ?, 10, 18, ?, ?, ?)`);
let seed = 7;
const rand = (n) => ((seed = (seed * 1103515245 + 12345) % 2147483648), seed % n);
for (let back = 1; back <= 16; back++) {
	const date = day(-back);
	if (weekday(date) === 0) continue;
	for (const e of Object.values(emp)) {
		if (e.key === 'maya' && date === day(-5)) continue; // sick
		if (e.key === 'lukman' && back % 6 === 0) continue; // absent now and then
		const start = e.key === 'maya' ? 780 : 480;
		const inMin = start - 12 + rand(e.key === 'bayu' ? 40 : 22);
		const outMin = start + 540 + rand(25);
		const photo = photos[e.key] ?? photos.rina;
		insert.run(e.id, date, start, start + 540, at(date, inMin), photo, e.loc.lat, e.loc.lng, at(date, outMin), photo, e.loc.lat, e.loc.lng, Math.max(0, inMin - start - 10), at(date, inMin), at(date, outMin));
	}
}
db.close();

// ---- Record every screen -------------------------------------------------------

const fixtures = { recorded: TODAY, roles: { admin: {}, employee: {} }, files: {} };
const keyOf = (url) => {
	const u = new URL(url);
	u.searchParams.sort();
	return u.pathname.slice('/api/v1'.length) + (u.searchParams.size ? `?${u.searchParams}` : '');
};

async function crawl(role, login, routes, extra) {
	const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 } });
	const page = await ctx.newPage();
	const pending = new Set();
	page.on('response', (res) => {
		const req = res.request();
		if (req.method() !== 'GET' || !res.url().startsWith(API)) return;
		const job = (async () => {
			const type = res.headers()['content-type'] ?? '';
			const key = keyOf(res.url());
			if (type.startsWith('image/')) fixtures.files[key.split('?')[0]] = `data:${type};base64,${(await res.body()).toString('base64')}`;
			else if (type.includes('json')) fixtures.roles[role][key] = { status: res.status(), body: await res.json() };
		})().catch(() => {});
		pending.add(job);
		job.finally(() => pending.delete(job));
	});
	await page.goto(`${BASE}/login`);
	await page.evaluate(
		async ([login, password]) => {
			await fetch('/api/v1/auth/login', { method: 'POST', headers: { 'content-type': 'application/json', 'x-haily-csrf': '1' }, body: JSON.stringify({ login, password }) });
		},
		[login, PASSWORD]
	);
	for (const r of routes) {
		await page.goto(BASE + r);
		await page.waitForLoadState('networkidle');
	}
	// Panels and dialogs that load on click.
	await page.evaluate(async (paths) => {
		for (const p of paths) await fetch(`/api/v1${p}`);
	}, extra);
	await page.waitForTimeout(300);
	await Promise.all(pending);
	await ctx.close();
}

const ownerToken = owner;
const requests = (await get(ownerToken, '/requests?status=all')).rows ?? [];
const records = (await get(ownerToken, `/attendance/daily?date=${TODAY}`)).rows ?? [];
const announcements = (await get(ownerToken, '/announcements')).rows;
const ids = Object.values(emp).map((e) => e.id);

await crawl(
	'admin',
	OWNER.login,
	[
		'/',
		'/employees',
		'/employees?status=inactive',
		...ids.map((id) => `/employees/${id}`),
		'/attendance',
		'/attendance?view=monthly',
		'/attendance?view=schedule',
		'/requests',
		'/requests?status=approved',
		'/requests?status=rejected',
		'/payroll',
		`/payroll/${period.id}`,
		'/announcements',
		'/announcements?tab=policies',
		'/announcements?tab=surveys',
		`/announcements/surveys/${survey.id}`,
		'/requests?id=1',
		'/requests?id=7',
		'/settings',
		'/settings/business',
		'/settings/locations',
		'/settings/work-hours',
		'/settings/attendance',
		'/settings/leave',
		'/settings/admins',
		'/settings/activity',
		'/settings/holidays',
		'/settings/backup'
	],
	[
		...requests.map((r) => `/requests/${r.id}`),
		...records.filter((r) => r.record?.id).map((r) => `/attendance/records/${r.record.id}`),
		...records.filter((r) => r.record?.id).map((r) => `/attendance/records/${r.record.id}/photo/in`),
		...ids.map((id) => `/attendance/employee/${id}`),
		...ids.map((id) => `/employees/${id}/leave-balance`),
		...announcements.map((a) => `/announcements/${a.id}`),
		...announcements.map((a) => `/announcements/${a.id}/reads`),
		...ids.map((id) => `/payroll/periods/${period.id}/slips/${id}`),
		...ids.map((id) => `/employees/${id}/assets`),
		`/policies/${rules.id}/acks`,
		'/requests?status=all'
	]
);

const rina = emp.rina;
const myRequests = await get(rina.token, '/me/requests');
const myDays = Array.from({ length: 6 }, (_, i) => day(-i));
await crawl(
	'employee',
	rina.phone,
	[
		'/me',
		'/me/attendance',
		...myDays.map((d) => `/me/attendance/${d}`),
		'/me/requests',
		...myRequests.map((r) => `/me/requests/${r.id}`),
		'/me/payslips',
		`/me/payslips/${period.id}`,
		'/me/info',
		...announcements.map((a) => `/me/info/${a.id}`),
		'/me/profile',
		'/me/profile/documents',
		'/me/profile/warnings',
		'/me/profile/assets',
		'/me/profile/edit',
		'/me/policies',
		`/me/policies/${rules.id}`,
		`/me/surveys/${survey.id}`,
		'/me/requests/new?kind=leave',
		'/me/requests/new?kind=reimbursement'
	],
	['/me/today', '/me/leave-balance', '/me/schedule', '/reimbursement-categories']
);
await browser.close();

fs.writeFileSync(OUT, `${JSON.stringify(fixtures)}\n`);
const count = (o) => Object.keys(o).length;
console.log(`recorded ${count(fixtures.roles.admin)} admin + ${count(fixtures.roles.employee)} employee answers, ${count(fixtures.files)} images → ${path.relative(ROOT, OUT)} (${Math.round(fs.statSync(OUT).size / 1024)} KB)`);
