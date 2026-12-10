# HAILY

HRIS ringan yang dipasang sendiri (self-host) untuk UMKM. Absen dengan selfie + GPS, pengajuan cuti/izin/lembur/reimbursement, gaji manual dan slip gaji, pengumuman — dari HP maupun laptop.

- **Dipasang sendiri** lewat Docker di komputer atau VPS milik usaha; data tersimpan di server usaha.
- **Akses dari mana saja** lewat Cloudflare Tunnel (HTTPS otomatis, tanpa buka port).
- **Web + APK Android**; tampilan di HP ikut diperbarui saat server diperbarui, tanpa pasang ulang APK.
- **Bahasa Indonesia & Inggris**, mode terang & gelap.

> Status: sedang dibangun (MVP). Lihat [rancangan teknis](docs/superpowers/specs/2026-12-10-haily-technical-design.md) dan [PRD](docs/prd.md).

## Struktur
```
server/   Rust (Axum + SQLite)
web/      SvelteKit (SPA)
mobile/   Capacitor (Android)
deploy/   Docker, docker-compose, install.sh
docs/     PRD, desain, rancangan teknis
```

## Pemasangan

Lihat [`deploy/README.md`](deploy/README.md).

## Pengembangan

Butuh Rust (stable) dan Node.js 22.

```bash
# Tampilan
cd web && npm install && npm run build

# Server (menyajikan web/build, data di ./data)
cd server && cargo run
# buka http://localhost:8080 — galeri komponen di /dev/components
```

Saat mengubah tampilan, jalankan `npm run dev` di `web/` (http://localhost:5173, API
diteruskan ke server di port 8080).

Pemeriksaan sebelum merge (juga dijalankan CI):

```bash
cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd web && npm run check && npm test && npm run build
```

Konfigurasi server lewat variabel lingkungan: `HAILY_DATA_DIR` (bawaan `./data`),
`HAILY_HOST` (`0.0.0.0`), `HAILY_PORT` (`8080`), `HAILY_LOG` (`info`).
