# HAILY — Rancangan teknis MVP

Tanggal: 10 Desember 2026
Status: disetujui untuk mulai dibangun
Acuan produk: [`docs/prd.md`](../../prd.md) · Acuan desain: [`docs/design/README.md`](../../design/README.md)

## 1. Maksud dan alasan

HAILY adalah HRIS ringan untuk UMKM dengan kurang dari 100 karyawan (fokus di bawah 50). Aplikasi ini dipasang sendiri oleh pemilik usaha yang bukan orang teknis, lewat Docker di komputer atau VPS miliknya, lalu diakses karyawan dari HP untuk absen selfie + GPS, mengajukan cuti, dan membaca slip gaji.

Pola produknya sama seperti Ente Photos atau Immich: server dipasang sendiri, aksesnya lewat web di browser atau lewat aplikasi di HP yang menunjuk ke server masing-masing.

### Tujuan teknis
- **Enteng.** Aplikasinya jalan nyaman di mesin 1 core / 1 GB RAM untuk 100 karyawan, dan web-nya cepat di HP Android murah.
- **Tetap kuat.** Absen dengan selfie dan GPS, deteksi GPS palsu di APK, aturan terlambat, rekap, slip PDF, cadangan otomatis.
- **Satu perintah pasang.** Setelah itu semua pengaturan dilakukan lewat panduan di browser.
- **Update tampilan di HP tanpa pasang ulang APK.**
- **Dua bahasa (ID bawaan, EN) dan mode terang/gelap** sejak awal.

### Bukan tujuan (MVP)
- Multi-usaha dalam satu instalasi. Satu instalasi untuk satu usaha.
- Aplikasi iOS native. Pengguna iPhone memakai web.
- Push notification (FCM). Butuh layanan pihak ketiga; pemberitahuan cukup di dalam aplikasi.
- Pengiriman email atau SMS. Server self-host belum tentu bisa mengirimnya.
- Semua yang tercantum di "Di luar MVP" pada PRD.

### Yang dianggap gagal walau secara teknis jalan
- Pemilik usaha butuh orang IT setelah aplikasi menyala.
- Absen gagal karena HTTPS, izin kamera, atau GPS tanpa panduan yang jelas di layar.
- Data hilang karena tidak ada cadangan, atau update yang merusak database.
- Waktu absen bisa diatur dari jam HP.

## 2. Pendekatan yang dipertimbangkan

| Bagian | Dipilih | Alternatif | Alasan |
|---|---|---|---|
| Server | **Rust (Axum) + SQLite** | Go + SQLite; PHP/Laravel + MySQL | Satu biner kecil, RAM sangat rendah, stabil berbulan-bulan tanpa diurus. SQLite cukup untuk <100 karyawan dan cadangannya cukup satu file. Laravel + MySQL jauh lebih berat. |
| Tampilan | **Vue 3 + frappe-ui (SPA statis, Vite)** — sejak 14 Des 2026; sebelumnya SvelteKit | Svelte; Leptos/Dioxus (Rust → WASM) | Pemilik memilih tampilan Frappe UI (lihat `2026-12-14-haily-frappe-ui-design.md`). Unduhan awal karyawan dijaga ≤ 250 KB gzip. |
| APK | **Capacitor** membungkus tampilan web yang sama | Tauri 2; Kotlin native; Flutter | Satu kode tampilan untuk web + APK. Capacitor punya plugin live update yang bisa di-host sendiri (`@capgo/capacitor-updater`). Plugin updater resmi Tauri belum mendukung Android. Kotlin/Flutter berarti membangun ~40 layar HP dua kali. |
| Akses dari internet | **Cloudflare Tunnel** (container `cloudflared`) | Port forwarding + Caddy; Tailscale Funnel | HTTPS otomatis, tidak perlu IP publik atau buka port (umum untuk koneksi di belakang NAT ISP). Catatan jujur: lalu lintas melewati Cloudflare, data tetap tersimpan di server usaha. |

Alasan memilih APK: karyawan cukup mengetuk ikon tanpa membuka browser. Bukan karena butuh fitur native berat. Bonus dari APK: deteksi GPS palsu.

## 3. Arsitektur

```
 HP karyawan (APK)          Laptop admin / iPhone
 ┌───────────────────┐      ┌───────────────────┐
 │ Capacitor shell   │      │ Browser           │
 │ ┌───────────────┐ │      │ ┌───────────────┐ │
 │ │ Vue SPA       │ │      │ │ Vue SPA       │ │
 │ └───────────────┘ │      │ └───────────────┘ │
 └─────────┬─────────┘      └─────────┬─────────┘
           └────── HTTPS (Cloudflare Tunnel) ──────┐
                                                   │
                 ┌─────────────────────────────────┴┐
                 │ Docker di server usaha            │
                 │  haily   : Rust + SQLite + SPA    │
                 │  cloudflared : tunnel             │
                 │  volume /data: db, foto, cadangan │
                 └───────────────────────────────────┘
```

- **Satu container `haily`** berisi biner Rust yang menyajikan API JSON di `/api/v1/*`, file SPA hasil build (disematkan ke biner), paket tampilan untuk live update APK, dan file APK untuk diunduh karyawan.
- **Container `cloudflared`** hanya butuh `TUNNEL_TOKEN`.
- **Semua data di satu volume `/data`**:
  - `haily.db` (SQLite, mode WAL)
  - `photos/` (selfie absen)
  - `files/` (dokumen, lampiran, logo)
  - `backups/`

### Struktur repositori
```
server/          Rust (Axum, sqlx/SQLite, tokio)
  migrations/    migrasi SQL berurutan
web/             Vue 3 + frappe-ui (Vite SPA, TypeScript)
  src/lib/i18n/  id.json, en.json
  src/pages/     halaman per URL (src/router.ts)
mobile/          proyek Capacitor Android + plugin kecil (Kotlin) untuk deteksi GPS palsu
deploy/          Dockerfile, docker-compose.yml, install.sh, .env.example
docs/            PRD, desain, rancangan ini, panduan pemasangan
.github/workflows/  CI: tes, image Docker (GHCR), APK
```

## 4. Keputusan inti

### 4.1 Data dan waktu
- **Uang** disimpan sebagai bilangan bulat Rupiah (`i64`), tanpa desimal.
- **Waktu** disimpan sebagai UTC.
  - Batas "hari kerja" dan tampilan memakai zona waktu usaha (WIB/WITA/WIT).
  - **Jam absen selalu jam server.** Jam dari HP tidak pernah dipakai untuk menilai.
- **Satuan cuti** hari penuh. Jatah di-reset 1 Januari dan sisanya tidak dibawa (sesuai PRD; bisa diatur di Pengaturan).
- **Migrasi** SQL berurutan dijalankan otomatis saat server menyala. Sebelum migrasi, server membuat cadangan otomatis.

### 4.2 Model data (garis besar)
Nama tabel dalam bahasa Inggris. Detail kolom diputuskan saat membangun.

| Area | Tabel |
|---|---|
| Usaha | `business` (satu baris: nama, logo, zona waktu, aturan absen), `locations` (nama, alamat, lat/lng, radius) |
| Akun | `users` (nama, no HP/email, hash sandi, peran admin, bahasa, tema), `sessions`, `invites` (token, berlaku 7 hari), `password_resets` |
| Karyawan | `employees` (user, nomor induk, jabatan, lokasi, status kerja, tgl masuk, kontrak, data pribadi, rekening, aktif/nonaktif), `documents`, `warnings` (SP1–3, masa berlaku) |
| Jadwal | `work_hours` (jam kerja bawaan per hari), `shifts`, `shift_assignments` (karyawan × tanggal → shift/libur) |
| Kehadiran | `attendance` (per karyawan per hari kerja: masuk/pulang, foto, lat/lng, akurasi, jarak, tanda, status), `attendance_corrections` |
| Pengajuan | `leave_types`, `leave_balances`, `requests` (jenis: cuti/izin/sakit/lembur/reimbursement, status, tanggal, jam, nominal, kategori, alasan, lampiran, keputusan), `reimbursement_categories` |
| Gaji | `payroll_periods` (bulan, status draf/terbit, dibuka kembali oleh), `payroll_items` (karyawan, gaji pokok, baris tunjangan, baris potongan, diterima) |
| Info | `announcements`, `announcement_reads`, `notifications` |
| Sistem | `activity_log` (tidak bisa diubah/dihapus), `app_meta` (versi skema, versi aplikasi) |

### 4.3 Akun dan sesi
- **Masuk** memakai nomor HP *atau* email, ditambah kata sandi. Sandi di-hash dengan Argon2id.
- **Tidak ada email/SMS.** Akun karyawan dibuat lewat **tautan undangan** dari Admin (berlaku 7 hari). Lupa sandi diselesaikan lewat **tautan atur ulang** yang dibuat Admin. Keduanya dikirim Admin lewat WhatsApp atau disalin.
- **Sesi:**
  - Web memakai cookie HttpOnly, `SameSite=Lax`, dengan header khusus untuk request yang mengubah data (anti-CSRF).
  - APK memakai token Bearer yang disimpan di penyimpanan aman perangkat.
- **Pembatasan percobaan masuk** per akun dan per IP.
- **Peran:** Admin dan Karyawan. Admin boleh sekaligus karyawan, dan bisa berpindah tampilan antara "Kelola usaha" dan "Akun saya". Admin pertama tidak bisa dicabut.

### 4.4 Alur absen
1. Tampilan meminta lokasi (akurasi tinggi, batas waktu sekitar 10 detik). Kalau gagal atau ditolak, absen tetap bisa dikirim dengan tanda "tanpa lokasi".
2. **Kamera depan** dibuka langsung, tanpa pilihan galeri.
   - Web memakai `getUserMedia`.
   - APK memakai izin kamera Android yang diteruskan ke WebView.
   - Selfie dikecilkan di HP menjadi JPEG kira-kira 720 px sisi terpanjang, sekitar 150 KB.
3. Server:
   - mencatat waktu (jam server),
   - memeriksa ukuran foto, meng-encode ulang, dan membuang EXIF,
   - menghitung jarak ke titik lokasi (haversine),
   - memberi tanda: di luar lokasi, tanpa lokasi, lokasi kurang akurat (bawaan 100 m), GPS palsu (laporan dari plugin APK),
   - menilai terlambat atau pulang cepat terhadap shift hari itu, atau jam kerja bawaan bila tidak ada shift, ditambah toleransi (bawaan 10 menit).
4. **Status harian:** Hadir, Terlambat, Tidak hadir, Alfa (ditandai Admin), Cuti, Izin, Sakit, Libur. Hari tanpa absen pulang ditandai "belum absen pulang".
5. **Shift melewati tengah malam:** absen pulang tetap tercatat di hari kerja tempat shift dimulai.
6. **Retensi foto:** tugas harian menghapus foto yang lebih tua dari pengaturan (30 hari / 90 hari bawaan / tidak pernah).

### 4.5 Pengajuan, gaji, slip
- **Pengajuan** (cuti, izin, sakit, lembur, reimbursement) memakai satu alur status: Menunggu → Disetujui / Ditolak / Dibatalkan.
  - Persetujuan satu tingkat oleh Admin.
  - Pengajuan yang melebihi sisa cuti tetap bisa dikirim dengan peringatan.
  - Pengajuan yang dibuat Admin atas nama karyawan langsung Disetujui dan tercatat di log.
- **Gaji sepenuhnya manual** (sesuai PRD). Diterima = gaji pokok + Σ tunjangan − Σ potongan.
  - "Catatan pendamping" (hadir/telat/alfa, jam lembur disetujui, reimbursement belum dibayar) hanya informasi.
  - Menerbitkan periode membuat slip terlihat oleh karyawan.
  - Membuka kembali periode tercatat di log.
- **Slip PDF dibuat di server.** Library PDF Rust dipilih saat membangun.
- **Ekspor spreadsheet** (rekap bulanan, rekap gaji) berupa `.xlsx` yang dibuat di server.

### 4.6 Pemberitahuan
Pemberitahuan hanya di dalam aplikasi, tanpa layanan luar. Contohnya pengajuan baru, keputusan pengajuan, slip terbit, pengumuman baru, absen bertanda, dan kontrak segera berakhir (30 hari sebelumnya). Tampilan mengecek saat dibuka, saat kembali ke depan, dan setiap sekitar 60 detik selama terbuka.

### 4.7 Bahasa dan tema
- **Bahasa:**
  - Semua teks tampilan ada di `web/src/lib/i18n/{id,en}.json`. Tidak ada teks yang ditulis langsung di komponen.
  - Server mengembalikan **kode error** (mis. `attendance.camera_required`), bukan kalimat.
  - Pilihan bahasa (ID/EN) disimpan per pengguna. Bawaannya mengikuti bahasa usaha (ID).
  - Format: Rupiah, tanggal, dan jam mengikuti bahasa (ID: `Rp4.350.000`, `08.00`; EN: `Rp4,350,000`, `08:00`).
- **Tema:**
  - Token semantik frappe-ui (`surface-*`, `ink-*`, `outline-*`), terang + gelap lewat `data-theme`.
  - Pilihan Terang / Gelap / Ikuti sistem disimpan per pengguna.
  - Komponen hanya memakai token, tidak pernah warna mentah.

### 4.8 APK, pemasangan, dan update
- **Satu APK untuk semua usaha.** Nama paket `id.haily.app`.
- **Menyambungkan HP ke server:**
  1. Halaman undangan (`https://<domain-usaha>/i/<token>`) menampilkan tombol unduh APK dari server itu, kode QR, dan opsi "lanjut di browser".
  2. Di layar pertama APK, karyawan memindai QR undangan atau menempel tautan. APK menyimpan alamat server, lalu karyawan membuat kata sandi.
  3. Isian alamat manual tetap disediakan sebagai jalan cadangan.
- **Live update tampilan (tanpa pasang ulang APK):**
  - Image Docker membawa paket tampilan (`web` hasil build, di-zip) beserta `manifest.json` (`version`, `sha256`, `min_apk_version`).
  - Saat dibuka, APK menanyakan manifest ke server usahanya. Bila versinya berbeda, paket diunduh lalu dipakai saat dibuka berikutnya, dengan `@capgo/capacitor-updater` mode manual.
  - Bila update tidak sehat (`notifyAppReady` tidak terpanggil), aplikasi kembali ke versi sebelumnya.
  - **Hasilnya: tampilan di HP selalu cocok dengan versi server.**
- **Perubahan native** (izin baru, plugin, ikon) butuh APK baru. Server menyebut `min_apk_version`; bila APK lebih lama, aplikasi meminta karyawan mengunduh APK terbaru dari server usaha. File APK ikut di dalam image Docker.
- **Update server:** `docker compose pull && docker compose up -d`.
  - Menu Pengaturan menampilkan "versi baru tersedia" dengan membaca daftar rilis publik (hanya membaca, bisa dimatikan).
  - Cadangan otomatis dibuat sebelum migrasi.

### 4.9 Pemasangan
- **`deploy/install.sh`** (target: satu perintah):
  1. memeriksa Docker,
  2. menanyakan token Cloudflare Tunnel,
  3. menulis `.env`,
  4. menjalankan `docker compose up -d`,
  5. menampilkan alamat untuk membuka panduan setup.
- **Image multi-arsitektur** (amd64 + arm64), supaya bisa jalan di mini PC, Raspberry Pi, atau STB bekas.
- **Panduan setup di browser** mengikuti desain 01.x (6 langkah; langkah 1–2 wajib). Langkah yang dilewati menjadi tugas di Beranda.
- **Peringatan HTTPS:** kalau aplikasi dibuka tanpa HTTPS, tampilan memberi tahu bahwa kamera dan GPS tidak akan bekerja di HP, lalu mengarahkan ke panduan Cloudflare Tunnel.
- **Kebutuhan server:**
  - Minimum: 1 core, 1 GB RAM, 10 GB disk.
  - Disarankan: 2 core, 2 GB RAM, 20–40 GB SSD.
  - Angka minimum ini harus dibuktikan dengan uji beban (lihat §6).

### 4.10 Cadangan
- **Cadangan harian otomatis:** `VACUUM INTO` ke `backups/` beserta daftar foto. Yang disimpan 7 cadangan terakhir.
- **Tombol "Unduh cadangan"** di Pengaturan menghasilkan zip berisi database dan file.
- **Pemulihan** dilakukan lewat perintah di `install.sh` (`restore <file>`) dan dijelaskan di panduan.

### 4.11 Keamanan dasar
- Semua endpoint Admin diperiksa perannya di server.
- Karyawan hanya bisa membaca data miliknya sendiri.
- Batas ukuran unggahan (foto 2 MB, dokumen 10 MB) dan pemeriksaan jenis file dari isinya, bukan dari ekstensi.
- Log aktivitas hanya bisa ditambah (append-only).
- Header keamanan standar dan CSP ketat untuk SPA.

## 5. Urutan pembangunan

Mengikuti urutan di PRD. Setiap tahap menghasilkan aplikasi yang bisa dicoba orang sungguhan.

| Tahap | Isi | Layar desain |
|---|---|---|
| M0 Fondasi | Struktur repo, CI, Dockerfile + compose, token tema + mode gelap, kerangka i18n, komponen dasar (tombol, lencana, sidebar, tab bar, ikon) | Komponen di Figma |
| M1 Akun & setup | Panduan setup 6 langkah, masuk, akun Admin, undangan, atur ulang sandi, pilih bahasa & tema | 01.x, 02.4, 03.4, 03.11, 09.01–09.02 |
| M2 Karyawan | Daftar, tambah, profil, dokumen & kontrak, SP, nonaktifkan | 03.x, 09.30–09.32 |
| M3 Kehadiran | Absen selfie + GPS (web), riwayat, rekap harian & bulanan, detail, koreksi, alfa, shift & jadwal mingguan, ekspor | 04.x, 09.03–09.13, 10.5 |
| M4 Pengajuan | Cuti, izin/sakit, lembur, reimbursement, kotak masuk Admin, tolak/setujui, buat atas nama karyawan | 05.x, 09.14–09.23, 09.33, 10.3–10.4 |
| M5 Gaji | Periode, input manual, salin bulan lalu, catatan pendamping, terbitkan, buka kembali, slip + PDF, ekspor | 06.x, 09.24–09.26, 10.7 |
| M6 Info & Beranda | Pengumuman, notifikasi, dasbor Beranda admin & karyawan | 02.x, 07.x, 09.27–09.29, 10.1–10.2, 10.6 |
| M7 Pengaturan | Profil usaha, lokasi, jam kerja, aturan absen, cuti & reimbursement, admin, log aktivitas, cadangan & pembaruan | 08.x |
| M8 APK | Proyek Capacitor, kamera/GPS, plugin deteksi GPS palsu, penyambungan via QR/tautan, live update, unduh APK dari server | 09.x di APK |
| M9 Siap rilis | `install.sh`, panduan pemasangan bergambar, uji beban, pengerasan keamanan, rilis v1.0 | — |

## 6. Pengujian
- **Server:** tes integrasi Rust dengan SQLite in-memory untuk setiap aturan bisnis. Terutama penilaian terlambat, shift lewat tengah malam, saldo cuti, perhitungan diterima, dan hak akses.
- **Tampilan:** cek tipe + tes komponen. Playwright untuk alur utama: setup, absen, pengajuan sampai keputusan, gajian.
- **Uji beban:** 100 karyawan absen masuk dalam 5 menit di mesin 1 vCPU / 1 GB. Targetnya p95 < 1 detik, tanpa error.
- **Uji di perangkat sungguhan** (dilakukan pemilik proyek): APK di HP Android, lewat Cloudflare Tunnel betulan.

## 7. CI/CD
- **Setiap PR:** `cargo fmt --check`, `clippy`, `cargo test`, cek tipe + tes web.
- **Di `main` dan tag rilis:**
  - build image multi-arch → `ghcr.io/donnyridwan/haily`,
  - build APK (Android SDK di GitHub Actions; keystore dari secrets) → dilampirkan ke rilis dan dimasukkan ke image.

## 8. Diserahkan ke pembangun
- Pilihan library rinci: PDF, xlsx, pemrosesan gambar, router dan komponen tampilan. Utamakan yang kecil, terawat, dan berlisensi bebas.
- Kolom rinci tiap tabel dan bentuk API.
- Ikon: Lucide lewat kelas `lucide-*` dari preset frappe-ui (`web/src/lib/components/icons.ts`).

## 9. Pertanyaan yang masih terbuka
1. **Domain dan merek dagang** untuk "HAILY". Sudah ada aplikasi kesehatan bernama Haily (bidang berbeda). Domain dan PDKI kelas software perlu dicek.
2. **Model bisnis:** gratis, berbayar sekali, atau jasa pemasangan. Ini memengaruhi lisensi repo.
3. **Periode gaji mingguan/harian** untuk pekerja harian. MVP: bulanan saja.
4. **Impor karyawan dari spreadsheet.** MVP: belum.
5. **Play Store.** MVP: APK diunduh dari server usaha.
