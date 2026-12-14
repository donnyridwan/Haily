# HAILY — Rombak tampilan dengan Vue 3 + Frappe UI

Tanggal: 14 Desember 2026. Status: menunggu persetujuan pemilik.

## 1. Maksud dan alasan

Pemilik tidak suka tampilan HAILY sekarang dan ingin tampilannya dirombak total memakai
Frappe UI (https://ui.frappe.io/), bukan sekadar ganti CSS. Frappe UI adalah library
komponen **Vue 3** (Tailwind CSS 3, Reka UI, ikon Lucide, MIT) yang dipakai Frappe HR,
Helpdesk, CRM, dan lain-lain. Pemilik memilih **menulis ulang web ke Vue 3 dan memakai
library Frappe UI yang asli** (bukan meniru tampilannya di Svelte).

Yang berubah hanya lapisan tampilan (`web/`). Fitur, alur, aturan bisnis, API server, dan
APK tetap sama.

## 2. Tujuan, bukan tujuan, dan yang dianggap gagal

**Tujuan**
- Semua layar yang ada sekarang (47 halaman di `web/src/routes`, termasuk 8 fitur v1.1)
  dibangun ulang dengan komponen dan pola tata letak Frappe UI.
  - Laptop (acuan 1280): `DesktopShell` + `Sidebar`, `PageHeader`, keluarga `List`
    untuk tabel, `Dialog`, `FormControl`/`TextInput`/`Select`/`DatePicker`, `Toast`,
    `Badge`, `Tabs`/`TabButtons`.
  - HP (acuan 390): `MobileShell` + `MobileNav`, `PageHeader` versi mobile,
    `ItemListRow`/kartu untuk daftar, `BottomSheet` untuk panel.
- Tema terang, gelap, dan ikuti sistem tetap ada (Frappe UI memakai `[data-theme="dark"]`
  di `<html>`, sama seperti HAILY sekarang).
- Bahasa Indonesia (bawaan) dan Inggris tetap lewat i18n.
- Web di browser, APK (Capacitor + live update), dan demo GitHub Pages tetap berjalan.
- Setelah selesai, satu kali peralihan: `main` berpindah dari Svelte ke Vue utuh.

**Bukan tujuan**
- Fitur baru, perubahan alur, atau perubahan API server.
- Lapisan data Frappe (`useCall`, `useDoc`, `createResource`, dll.) — HAILY tetap memakai
  klien API-nya sendiri (`/api/v1`, Bearer untuk APK, CSRF header).
- Komponen Frappe UI yang tidak dibutuhkan HAILY (Editor/TipTap, CodeEditor, Charts
  kecuali benar-benar perlu, CommandPalette, KeyboardShortcutsDialog).
- Memperbarui Figma lebih dulu (lihat 6).

**Dianggap gagal walau jalan**
- Ada fitur atau isian yang hilang dibanding versi Svelte.
- Teks bahasa Inggris "bocor" di tampilan berbahasa Indonesia (dari string bawaan Frappe UI).
- Status hanya dibedakan dengan warna.
- Absen (kamera depan langsung + GPS + jam server) jadi lebih lambat atau kurang andal.
- Aplikasi terasa berat di HP Android murah: muatan awal JavaScript halaman Beranda
  karyawan melebihi **250 KB gzip** (sekarang seluruh JS SvelteKit ±275 KB gzip, dibagi per
  halaman).
- APK yang sudah terpasang tidak bisa menerima tampilan baru lewat live update.

## 3. Batasan

- Aturan di `CLAUDE.md` tetap berlaku: jam absen dari server, uang `i64`, semua teks lewat
  i18n (id + en dengan kunci yang sama, dites), status selalu dengan kata, selfie dari kamera
  depan langsung, dll.
- Frappe UI 1.3: butuh `vue >=3.5`, `vue-router ^4`, `tailwindcss >=3.4.2 <4` (Tailwind 4
  belum didukung), Node >= 20.19.
- Server menyematkan `web/build` lewat rust-embed; APK memakai `webDir: ../web/build`; demo
  dibangun ke `web/build-demo` dengan base `/Haily`. Jalur keluaran ini tetap.
- CSP server: `script-src` hanya `'self'` + hash skrip inline; `style-src` mengizinkan
  inline; font harus dari server sendiri. Frappe UI membawa font Inter sendiri
  (`frappe-ui/src/fonts`), jadi tidak perlu Google Fonts. Skrip awal tema tetap file
  terpisah (`theme-init.js`), tanpa skrip inline.
- APK lama harus tetap bisa memakai bundel baru: bundel Vue tetap memanggil
  `notifyAppReady` dan jembatan native yang sama (`#lib/app/native`), jadi
  `MIN_APK_VERSION` tidak naik.

## 4. Pendekatan yang dipertimbangkan

| | Pendekatan | Untung | Rugi |
|---|---|---|---|
| **A (dipilih pemilik)** | Tulis ulang `web/` ke Vue 3 + library frappe-ui asli | Komponen asli (DatePicker, Combobox, Dialog, List, shell mobile/desktop), mode gelap bawaan, ikut pembaruan Frappe | Semua layar ditulis ulang; tes, demo, dan aturan proyek disesuaikan; ganti stack |
| B | Tetap Svelte, bangun ulang komponen meniru Frappe UI | Lebih murah, tes tetap | Tiruan: detail dikejar sendiri, tidak ikut pembaruan |
| C (dibuang) | Vue 3 tanpa frappe-ui, komponen sendiri | — | Tidak memberi apa yang diminta |

Pemilik memilih A: permintaannya "pakai Frappe UI" dan "benar-benar rombak".

## 5. Rancangan

### 5.1 Stack web baru
- Vite + Vue 3 (Composition API, `<script setup lang="ts">`) + TypeScript + vue-router 4 +
  Tailwind 3.4 dengan preset `frappe-ui/tailwind` + `frappe-ui`.
- Aplikasi dibungkus `FrappeUIProvider`.
- Router: riwayat (history) untuk web dan APK; hash + base `/Haily` untuk build demo.
  URL semua halaman tetap sama seperti sekarang (tautan undangan `/i/<token>`, reset `/r/...`,
  notifikasi yang menyimpan link seperti `/me/requests/12`, dll. harus tetap berlaku).
- Ikon: Lucide lewat cara Frappe UI (`lucide-<nama>` / `icon-left`), menggantikan
  `@lucide/svelte`.
- `dayjs` locale `id`/`en` mengikuti bahasa pengguna (nama hari/bulan di DatePicker).

### 5.2 Yang dibawa dari kode sekarang
Logika non-tampilan dipindahkan, bukan ditulis ulang dari nol:
- `lib/api/client.ts`, `lib/format.ts`, logika per area (`requests/logic.ts`,
  `surveys/logic.ts`, `attendance/week.ts`, dsb.) beserta tes-tesnya.
- `lib/i18n/*.json` apa adanya; fungsi `t()`/`tError()` di-port dari rune Svelte ke
  reaktivitas Vue.
- `lib/session`, `lib/app/native` (mode APK), `lib/demo/mock.ts` + `fixtures.json`.
- Subpath import `#lib/...` dengan ekstensi eksplisit tetap dipakai.

### 5.3 Token dan warna
- Token Frappe UI (`surface-*`, `ink-*`, `outline-*`, skala radius/teks/bayangan) menjadi
  token desain HAILY. `docs/design/tokens.css`, salinannya di `web/src/lib/theme/tokens.css`,
  dan tes "harus identik" dihapus; dokumen desain menunjuk ke token Frappe UI.
- Penjaga warna mentah tetap: tes gagal bila `.vue`/`.ts`/`.css` di `src` memuat `#hex`,
  `rgb()`/`hsl()`, kelas Tailwind warna arbitrer (`bg-[#...]`), atau kelas palet langsung
  (`bg-blue-500`). Hanya kelas token semantik yang boleh.
- Warna merek: pakai palet netral bawaan Frappe UI; logo HAILY tetap dengan warnanya.
  *(Keputusan saya — mudah diubah lewat konfigurasi preset.)*

### 5.4 Teks dan Frappe UI
- Semua teks yang terlihat lewat `t()`. Untuk komponen Frappe UI yang punya teks bawaan
  berbahasa Inggris, teks diisi lewat prop (`placeholder`, `todayLabel`, label tombol, dll.).
- Komponen yang teks Inggrisnya tidak bisa diganti tidak dipakai, atau dibungkus komponen
  HAILY tipis. Tes i18n diperluas: render tiap halaman dalam bahasa Indonesia di build demo
  dan gagal bila ada string dari daftar teks bawaan Frappe UI yang muncul.

### 5.5 Komponen rumah
`web/src/lib/components/` tetap ada, tapi isinya pembungkus tipis di atas Frappe UI hanya
bila perlu (mis. `StatusBadge` = `Badge` + kata status; `MoneyInput` untuk Rupiah;
`Camera` untuk selfie; `MapView`). Galeri `/dev/components` tetap ada untuk komponen rumah.

### 5.6 Tata letak
- Laptop: `DesktopShell` dengan `Sidebar` (menu admin sama dengan sekarang), `PageHeader`
  di tiap halaman, tabel memakai `List` dari `frappe-ui/list`.
- HP: `MobileShell` + `MobileNav` (tab bawah karyawan sama dengan sekarang), daftar sebagai
  baris/kartu. Panel samping di laptop menjadi `BottomSheet`/halaman penuh di HP.
- Kedua peran tetap bisa dipakai di kedua ukuran layar, seperti sekarang:
  - **Admin di HP:** shell dipilih menurut lebar layar. Di HP, admin memakai `MobileShell`
    dengan tab bawah admin yang sekarang (`adminTabs`), dan tiap `List` tampil sebagai
    kartu/baris.
  - **Karyawan di laptop:** area `/me` tetap kolom tengah selebar 480px dengan tata letak HP.
- Contoh layar ("Recipes") di situs Frappe UI dan Frappe HR menjadi acuan visual.

### 5.7 Peramban dan HP lama
- APK mendukung Android 7+ (`minSdkVersion 24`), tapi warnanya ditentukan WebView, yang
  diperbarui lewat Play Store. Token Frappe UI ditulis dalam `oklch()`, yang baru dikenal
  Chrome/WebView 111.
- Build menambahkan langkah PostCSS yang menulis cadangan `rgb()` untuk setiap warna
  `oklch()` (mis. `@csstools/postcss-oklab-function`), sehingga warna tetap tampil di WebView
  lama. Fitur CSS lain yang lebih baru (`color-mix`, `:has()`) diperiksa saat membangun:
  dipakai hanya bila tampilannya tetap layak tanpa fitur itu.
- Target minimum: Chrome/Android System WebView 90. Diuji sekali dengan Chromium versi itu
  sebelum peralihan. *(Keputusan saya.)*

### 5.8 Pengujian
- Tes logika murni (`*.spec.ts`) dibawa dan tetap jalan di Vitest.
- Tes komponen rumah ditulis ulang untuk Vue (Vitest mode browser Chromium,
  `CHROMIUM_PATH` di sesi cloud).
- Tes i18n (kunci dan placeholder sama), tes tema, penjaga warna mentah tetap.
- Penjaga tabrakan kelas global/lokal (`classes.spec.ts`) dihapus: Vue memakai style
  `scoped` dan utilitas Tailwind, jadi masalah itu tidak ada lagi.
- Regresi screenshot (`web/tests/visual`) tetap: baseline baru diambil dari artefak CI dan
  diperiksa sebelum di-commit.
- `npm run check` memakai `vue-tsc`.

### 5.9 Cara pengerjaan dan peralihan
- Dikerjakan di cabang `claude/loving-euler-fx44wj`; `main` tetap Svelte sampai semua layar
  selesai dan semua pemeriksaan lulus, lalu satu kali digabung ke `main`.
  *(Keputusan saya — menulis ulang setengah jalan di `main` akan merusak aplikasi yang
  dipakai.)*
- Acuan daftar fitur: commit `ab9c663` (v1.1 + perbaikan review). Selama rombakan `main`
  tidak menerima fitur baru; perbaikan bug boleh masuk dan ikut di-port ke cabang Vue.
  *(Keputusan saya.)*
- Titik tinjau pemilik, lewat tangkapan layar build demo (laptop + HP, terang + gelap):
  1. setelah shell + layar absen karyawan;
  2. setelah layar daftar admin pertama (Karyawan).
  Bila tampilannya tidak disukai, arah diubah di titik itu, sebelum layar lain dibangun.
  *(Keputusan saya — tanpa ini, ketidakcocokan baru ketahuan setelah 47 layar selesai.)*
- Urutan:
  1. Fondasi: proyek Vite/Vue/Tailwind/frappe-ui, router, i18n, tema, klien API, sesi,
     shell laptop + HP, mode APK, build demo, CI.
  2. Masuk, setup, undangan, reset kata sandi.
  3. Layar karyawan di HP, dimulai dari **absen** (kamera + GPS), lalu beranda, riwayat,
     pengajuan, slip, info, profil, kebijakan, survei.
  4. Layar admin di laptop: beranda, karyawan, kehadiran, pengajuan, penggajian,
     pengumuman/kebijakan/survei, lalu Pengaturan.
  5. Penutup: baseline screenshot, rekam ulang data demo (sekaligus menutup kekurangan v1.1),
     ukur bundel, perbarui dokumen.
- Pada akhirnya `CLAUDE.md`, rancangan teknis (stack, 4.7 tema), README web, dan
  `docs/design/README.md` diperbarui ke stack baru.

## 6. Figma

Figma (halaman Trackly) tidak lagi menjadi acuan piksel selama rombakan; acuannya contoh
Frappe UI. Figma diperbarui **setelah** kode selesai, dari tangkapan layar build demo.
*(Keputusan saya — mendesain ulang 60+ frame dulu menunda rombakan tanpa banyak manfaat,
karena tampilan kini ditentukan library.)*

## 7. Yang diserahkan ke pembangun
- Pemetaan komponen per layar dan nama berkas/folder halaman.
- Pilihan pustaka tes Vue (mis. `vitest-browser-vue` atau `@vue/test-utils`).
- Pembagian chunk/lazy loading untuk memenuhi anggaran 250 KB gzip.
- Detail jarak, ukuran, dan susunan dalam batas pola Frappe UI.
