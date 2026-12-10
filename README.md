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
