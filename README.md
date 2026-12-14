# HAILY

**HRIS ringan untuk UMKM yang dipasang di server sendiri.** Karyawan absen dengan selfie + GPS dari HP,
mengajukan cuti/izin/lembur/reimbursement, dan membaca slip gaji. Pemilik mengatur semuanya dari laptop.
Gratis, sumber terbuka, dan datanya tetap di komputer usaha Anda.

[![CI](https://github.com/donnyridwan/haily/actions/workflows/ci.yml/badge.svg)](https://github.com/donnyridwan/haily/actions/workflows/ci.yml)
[![Rilis](https://img.shields.io/github/v/release/donnyridwan/haily?label=rilis)](https://github.com/donnyridwan/haily/releases/latest)
[![Lisensi: AGPL-3.0](https://img.shields.io/badge/lisensi-AGPL--3.0-blue)](LICENSE)

<p>
  <img src="docs/images/admin-home.png" alt="Beranda admin di laptop" width="68%">
  <img src="docs/images/phone-home.png" alt="Beranda karyawan di HP" width="25%">
</p>

**[▶ Coba demo](https://donnyridwan.github.io/Haily/)**: berjalan di browser dengan data contoh. Bisa dilihat
sebagai Admin atau Karyawan, tapi perubahan tidak disimpan.

*English summary at the [bottom of this page](#english). [Live demo](https://donnyridwan.github.io/Haily/) with sample data.*

## Fitur

| | |
|---|---|
| **Absen** | Selfie dari kamera depan (bukan galeri) + GPS dengan radius per lokasi. Jam absen memakai jam server, bukan jam HP. Absen di luar lokasi, tanpa GPS, atau dengan lokasi palsu (terdeteksi di aplikasi Android) ditandai untuk admin. Shift, termasuk shift lewat tengah malam, dan jadwal mingguan. Hari libur nasional dan libur khusus usaha. |
| **Karyawan** | Data karyawan, kontrak dan pengingat habis kontrak atau masa percobaan, dokumen, surat peringatan (SP), barang yang dipegang, proses keluar, banyak lokasi/cabang. |
| **Pengajuan** | Cuti (saldo otomatis), izin, lembur, reimbursement dengan foto nota, koreksi absen, dan perubahan data diri. Admin menyetujui atau menolak dari kotak masuk. |
| **Gaji** | Gaji diisi manual per periode, lalu slip PDF diterbitkan ke karyawan. HAILY tidak menghitung pajak/BPJS. Catatan pendukung (terlambat, lembur, reimbursement) hanya sebagai rujukan. |
| **Info** | Pengumuman, kebijakan perusahaan dengan konfirmasi baca, survei (bisa anonim), notifikasi di aplikasi, log aktivitas, rekap kehadiran bulanan ke Excel. |
| **Sistem** | Web untuk laptop dan HP, plus APK Android. Bahasa Indonesia & Inggris, mode terang/gelap. Cadangan harian otomatis. Tanpa email, SMS, atau layanan berbayar. |

Cocok untuk usaha dengan kurang dari 100 karyawan (toko, kafe, bengkel, klinik, kantor kecil).

<p>
  <img src="docs/images/admin-attendance.png" alt="Rekap kehadiran harian" width="49%">
  <img src="docs/images/admin-employees-dark.png" alt="Daftar karyawan, mode gelap" width="49%">
</p>

## Pasang

Yang dibutuhkan:

- Komputer yang menyala selama jam kerja: mini PC, laptop bekas, Raspberry Pi 4/5, atau VPS.
  Minimal 1 core, RAM 1 GB, disk 10 GB, Linux (amd64/arm64). Windows/Mac juga bisa dengan Docker Desktop.
- [Docker](https://docs.docker.com/engine/install/).
- Domain di Cloudflare (gratis) untuk HTTPS lewat Cloudflare Tunnel. Kamera dan GPS di HP hanya jalan lewat HTTPS.

Lalu jalankan:

```bash
curl -fsSL https://raw.githubusercontent.com/donnyridwan/haily/main/deploy/install.sh -o install.sh
sh install.sh
```

Installer menanyakan token Cloudflare Tunnel, menjalankan HAILY, lalu menampilkan alamatnya. Buka alamat itu
dari laptop untuk mengisi data usaha, lokasi, jam kerja, dan karyawan.

📖 **Panduan lengkap langkah demi langkah:** [docs/install-guide.md](docs/install-guide.md)
(membuat tunnel, setup usaha, mengundang karyawan, masalah umum).

### Karyawan masuk

Admin membuat **tautan undangan** untuk tiap karyawan dan mengirimnya lewat WhatsApp. Karyawan membuka tautan,
membuat kata sandi, lalu bisa langsung absen dari browser HP. Di halaman yang sama ada tombol unduh
**aplikasi Android** (APK) dari server usaha Anda sendiri. Lupa kata sandi? Admin membuat tautan atur ulang.

### Sehari-hari

```bash
sh ~/haily/install.sh update              # perbarui ke versi terbaru (database dicadangkan dulu)
sh ~/haily/install.sh backups             # salin cadangan harian ke komputer ini
sh ~/haily/install.sh restore cadangan.zip
```

Cadangan juga bisa diunduh dari **Pengaturan → Cadangan & pembaruan**. Halaman itu juga memberi tahu
bila ada versi baru.

## Data dan privasi

- Semua data (database SQLite, foto absen, dokumen) tersimpan di volume Docker `haily-data` di server Anda.
- HAILY tidak mengirim data ke mana pun. Satu-satunya akses keluar adalah pengecekan versi baru ke daftar rilis publik GitHub.
- Foto selfie otomatis dihapus setelah 90 hari (bisa diubah).
- Setiap foto yang diunggah disimpan ulang di server tanpa data EXIF (termasuk lokasi di dalam file foto).

## Bantuan

- Ada masalah atau ide? Buka [issue baru](https://github.com/donnyridwan/haily/issues/new/choose).
- Masalah umum (kamera tidak jalan, tunnel tidak tersambung) ada di [panduan pemasangan](docs/install-guide.md#masalah-umum).

## Pengembangan

```
server/   Rust (Axum + SQLite): API, juga menyajikan web dan APK
web/      Vue 3 + frappe-ui (SPA): satu kode untuk laptop, HP, dan APK
mobile/   Capacitor (Android)
deploy/   Dockerfile, docker-compose, install.sh
docs/     PRD, desain, rancangan teknis
```

Butuh Rust (stable) dan Node.js 22.

```bash
cd web && npm install && npm run build   # tampilan
cd server && cargo run                   # server di http://localhost:8080, data di ./data
```

Saat mengubah tampilan, jalankan `npm run dev` di `web/` (http://localhost:5173; API diteruskan ke port 8080).
Galeri komponen ada di `/dev/components`.

Pemeriksaan sebelum merge (juga dijalankan CI):

```bash
cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd web && npm run check && npm test && npm run build
```

Variabel lingkungan server: `HAILY_DATA_DIR` (bawaan `./data`), `HAILY_HOST` (`0.0.0.0`),
`HAILY_PORT` (`8080`), `HAILY_LOG` (`info`).

Dokumen rancangan: [PRD](docs/prd.md), [rancangan teknis](docs/superpowers/specs/2026-12-10-haily-technical-design.md),
[desain](docs/design/README.md). Aturan kode untuk kontributor ada di [CLAUDE.md](CLAUDE.md).
Membangun image Docker sendiri: [deploy/README.md](deploy/README.md).
Demo GitHub Pages: data contoh di `web/src/lib/demo/fixtures.json`, direkam ulang dengan
[`tools/demo/record.mjs`](tools/demo/record.mjs) bila bentuk API berubah.

<a id="english"></a>
## English

HAILY is a lightweight, self-hosted HR system for small Indonesian businesses (under 100 employees).
Employees clock in with a front-camera selfie and GPS (server time, geofenced, mock locations flagged in the Android app),
request leave, overtime, reimbursements, attendance corrections and data changes, answer surveys, and read payslips and company policies from their phone, on the web or with the Android app.
The owner manages employees, schedules, approvals and manual payroll from a laptop.
It is one Docker container (Rust + SQLite) plus an optional Cloudflare Tunnel, and needs no email, SMS or paid services.
The UI is available in Indonesian and English (switch in your profile).

Install with `sh install.sh` as shown [above](#pasang). The full guide is in Indonesian: [docs/install-guide.md](docs/install-guide.md).

## Lisensi

[AGPL-3.0](LICENSE). Anda bebas memakai, mengubah, dan memasang HAILY untuk usaha sendiri.
Kalau Anda menyebarkan versi yang diubah, atau menjalankannya sebagai layanan untuk orang lain,
kode sumber perubahan itu harus ikut dibuka dengan lisensi yang sama.
