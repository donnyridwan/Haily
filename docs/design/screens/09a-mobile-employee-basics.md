# 09 HP Karyawan (Employee mobile) 09.01–09.10 — Figma section `63:8668` (EN `84:9888`)

Notation: tokens without `--` (e.g. `text-secondary` = `var(--text-secondary)`). Sizes in px. Frame 390x844, bg-surface. Default text Inter 14/20 Regular `text-primary`. "Mono" = Space Mono Regular.
Phone status bar (h44, `09.41`) is a device mock — do NOT build it (use safe-area insets instead).
Phone input box = h38, pad 0 10 0 11, gap8, radius 8, bg-surface, 1px border-default; label 13 Medium (gap6); focused = border `icon-primary`; read-only = bg-muted; error = border `status-red-text` + helper 12 `status-red-text`.
Tombol HP (Ukuran=HP) = h44, full width, pad 0 16, radius 10 (radius-button-lg), 14 Medium, shadow-xs. Primer = action-primary-bg/action-primary-text; Sekunder = bg-surface + 1px border-default, text-primary.
Lencana (component `34:895`) = row gap6: dot 7x7 radius 2 + label 13 Regular `text-body`. Colors: Abu dot icon-secondary; Hijau dot status-green-text; Kuning dot status-yellow-text. Always dot + word.
Sub-page header "Kepala" = h52, pad 0 16, gap10, bottom 1px border-default: leading ikon 20 (arrowLeft or x) + title 17 Medium.
Card = radius 10, 1px border-default, bg-surface. List rows inside cards divided by 1px border-subtle.

## Shared: Tab Bar Karyawan (component `34:1057`) — used on 09.03–09.05
- h78, pad 0 6 24 6 (24 = home-indicator area → use safe-area-inset-bottom), bg-surface, top 1px border-default; 5 equal tabs
- Tab: column gap4, pt10, centered; icon box 24 with ikon 22; label 11
- Active: label 11 Medium text-primary, icon primary, 2px x 28 marker `icon-primary` at top edge (centered). Inactive: label 11 Regular text-secondary
- Tabs (ID → EN): ikon/home `Beranda` → `Home`; ikon/clock `Kehadiran` → `Attendance`; ikon/inbox `Pengajuan` → `Requests`; ikon/wallet `Slip` → `Payslips`; ikon/user `Profil` → `Profile`

---

## 09.01 Undangan · buat kata sandi — `63:8219` (EN `84:9889`) — 390 phone

Layout
- Content column pad 40 20 20 20, gap18, full height
  - Business logo 44x44 radius 11 bg accent-brand, `TM` 14 Medium text-inverse
  - Title block gap6: 24 Medium; body 14 text-body
  - Field "Masuk dengan" (read-only, bg-muted): ikon/smartphone 15 + phone
  - Field "Kata sandi baru" (focused, border icon-primary): masked + ikon/eye 15; helper 12 text-secondary
  - Field "Ulangi kata sandi": masked + ikon/eye 15
  - Spacer (flex) → button pinned to bottom
  - Tombol Primer HP
  - Footer row centered gap6: ikon/clock 13 + 12 text-secondary

Strings (ID → EN)
- `Halo, Rina Wulandari` → `Hi, Rina Wulandari` (name sample)
- `Hendra mengundangmu ke Toko Maju Jaya. Buat kata sandi untuk mulai absen dari HP ini.` → `Hendra invited you to Toko Maju Jaya. Create a password to start clocking in from this phone.` (inviter + business = sample)
- `Masuk dengan` → `Signs in with`; `0813-8820-4471` (sample)
- `Kata sandi baru` → `New password`; `Minimal 8 karakter` → `At least 8 characters`
- `Ulangi kata sandi` → `Confirm password`
- `Simpan & masuk` → `Save & sign in`
- `Tautan berlaku sampai 17 Des 2026` → `Link valid until 17 Dec 2026` (date sample = invite expiry, 7 days)

Inputs/states: identifier read-only (from invite). Password min 8; confirm must match (error style per 09.02). Expired/invalid link state not drawn.

---

## 09.02 Masuk — `63:8261` (EN `84:9922`)

Layout: same as 09.01 skeleton (pad 40 20 20 20, gap18): logo 44, title block, 2 fields, spacer, Tombol Primer HP.
- Identifier box: ikon/smartphone 15 + value
- Password box in ERROR state: border status-red-text; ikon/lock 15 + masked + ikon/eye 15; error text 12 status-red-text below

Strings (ID → EN)
- `Masuk ke Toko Maju Jaya` → `Sign in to Toko Maju Jaya`
- `Pakai nomor HP atau email yang didaftarkan Admin.` → `Use the phone number or email your Admin registered.`
- `Nomor HP atau email` → `Phone number or email`; `0813-8820-4471` (sample)
- `Kata sandi` → `Password`
- `Kata sandi salah. Coba lagi atau minta Admin membuat tautan atur ulang.` → `Wrong password. Try again or ask your Admin for a reset link.` (server error code → i18n)
- `Masuk` → `Sign in`

---

## Shared: Employee home (09.03–09.05)

Layout
- Header h52, pad 0 16, gap10, bottom 1px border-default: greeting 20 Medium (flex) + bell button 32 (ikon/bell 20, unread dot 7 circle status-red-text at 19,5)
- Content pad16, column gap12 (scrolls), then Tab Bar (Beranda active)
  - Attendance card: pad16, gap14, radius 10, 1px border-default, shadow-xs
    - Top row gap6: ikon/calendar 14 + date 13 text-secondary + spacer + Lencana
    - Clock row gap10, baseline-aligned: big time 44 Medium (Inter) text-primary + shift block (pb8): shift name 13 Medium / hours 13 text-secondary
    - (09.03/09.04) Location strip h40, pad 0 12, gap8, radius 8, bg-muted: ikon/mapPin 16 + text 14 + distance Mono 12 text-secondary
    - (09.03/09.04) Tombol Primer HP
  - Summary row gap10: two equal cards pad12 gap4
    - Leave: label 13 text-secondary; value `9` 24 Medium + unit 13 text-secondary (gap4, baseline)
    - Latest request: label 13 text-secondary; title 13 Medium; Lencana Kuning
  - Section title (pt4, gap6): `Pengumuman` 16 Medium + count pill (pad 2 6, radius 5, bg-muted, 1px border-subtle, 11 Medium text-body) + spacer + link `Semua` 13 Medium + ikon/chevronRight 14
  - Announcements card: rows pad12 gap10: icon tile 28 radius 7 bg-muted (ikon/megaphone 14) + text (gap2): top row (unread dot 7 circle `chart-line` + title 14 + time 12 text-secondary) + body 13 text-body (2 lines). Unread title Medium; read title Regular, no dot

Shared strings (ID → EN) — samples marked
- `Halo, Rina` → `Hi, Rina` (name sample)
- `Rab, 10 Des 2026` → `Wed, 10 Dec 2026` (sample, server date in business TZ)
- `Shift pagi` → `Morning shift`; `08.00 – 17.00` → `08:00 – 17:00`
- `Di dalam radius Toko Pusat` → `Inside Main Store radius`; `24 m` (sample)
- `Sisa cuti` → `Leave balance`; `9` `hari` → `days`
- `Pengajuan terakhir` → `Latest request`; `Cuti 22–24 Des` → `Leave 22–24 Dec`; Lencana Kuning `Menunggu` → `Pending`
- `Pengumuman` → `Announcements`; `1 baru` → `1 new`; `Semua` → `All`
- `Libur Natal & tahun baru` / `2 jam` → `Christmas & New Year holiday` / `2 hrs` (sample)
- `Toko tutup 25 Des dan 1 Jan. Shift 24 dan 31 Des pulang 15.00.` → `Store closed 25 Dec and 1 Jan. Shifts on 24 and 31 Dec end at 15:00.` (sample)
- `Stok opname Sabtu` / `Kemarin` → `Stocktake on Saturday` / `Yesterday` (sample)
- `Staf gudang masuk 07.00, lembur dihitung dari jam pulang.` → `Warehouse staff start at 07:00, overtime counts from end time.` (sample)

## 09.03 Beranda · belum absen — `63:8293` (EN `84:9947`)
- Lencana Abu `Belum absen` → `Not clocked in`
- Big time = live server clock `07.48` (sample) → EN `07:48`
- Button Primer `Absen masuk` → `Clock in`
- States: location strip shows inside-radius; outside-radius variant not drawn here (see 09.10)

## 09.04 Beranda · sudah masuk — `63:8402` (EN `84:10008`)
- Lencana Hijau `Hadir · masuk 07.48` → `Present · in at 07:48`
- Big time `16.58` (live clock sample)
- Button Primer `Absen pulang` → `Clock out`

## 09.05 Beranda · selesai hari ini — `63:8511` (EN `84:10069`)
- Lencana Hijau `Selesai` → `Done`; big time `17.04` (clock-out time)
- Replaces location strip + button with:
  - Recap box: radius 8, 1px border-default, 3 equal cells (pad 8 10, gap2, right divider 1px border-default): label 12 text-secondary / value 13 Medium
    - `Masuk` `07.48` → EN label shows `Sign in` (Figma EN bug; use `In`); `Pulang` `17.04` → `Out`; `Lokasi` `Di lokasi` → `Location` `On-site`
  - Note 13 text-secondary: `Terima kasih, sampai besok. Shift besok: Pagi 08.00–17.00.` → `Thanks, see you tomorrow. Tomorrow's shift: Morning 08:00–17:00.`
- Card height 228 (vs 222)

---

## 09.06 Izin kamera & lokasi — `63:8623` (EN `84:10136`)

Layout
- Kepala: ikon/arrowLeft + `Absen masuk`
- Content pad 28 20 20 20, gap16
  - Icon row (pt10 pb6, gap14, centered): two tiles 56 radius 16 bg-muted with ikon/camera 26, ikon/mapPin 26
  - Title 22 Medium; body 14 text-body
  - Card with 3 rows (pad 12 14, gap12, top-aligned): ikon 18 + text (title 14 Medium, desc 13 text-secondary, gap2)
  - Spacer; Tombol Primer HP

Strings (ID → EN)
- `Absen masuk` → `Clock in`
- `Izinkan kamera dan lokasi` → `Allow camera and location`
- `Dibutuhkan sekali di absen pertama. Setelah itu absen cukup dua langkah.` → `Needed once on your first clock-in. After that it's just two taps.`
- ikon/camera `Kamera depan` → `Front camera`; `Selfie sebagai bukti untuk Admin. Tidak ada pencocokan wajah otomatis.` → `A selfie as proof for your Admin. No automatic face matching.`
- ikon/mapPin `Lokasi` → `Location`; `Dicek hanya saat kamu menekan tombol absen, bukan sepanjang hari.` → `Checked only when you tap clock in, not all day.`
- ikon/clock `Penyimpanan foto` → `Photo storage`; `Foto absen disimpan di server Toko Maju Jaya dan dihapus otomatis setelah 90 hari.` → `Clock-in photos are stored on Toko Maju Jaya's server and deleted automatically after 90 days.` (business name + 90 = from settings)
- `Lanjut, izinkan` → `Continue & allow`

---

## 09.07 Kamera ditolak — `64:8389` (EN `84:10168`)

Layout
- Kepala: ikon/arrowLeft + `Absen masuk`
- Content pad 28 20 20 20, gap16
  - Icon (pt10 pb6, centered): tile 60 radius 16 bg `status-red-bg` with ikon/cameraOff 28
  - Title 22 Medium; body 14 text-body
  - Steps card: 3 rows pad 12 14, gap12, centered: number circle 22 bg-muted (11 Medium text-body) + text 14
  - Spacer; Tombol Primer HP; Tombol Sekunder HP (gap16 between)

Strings (ID → EN)
- `Kamera tidak diizinkan` → `Camera not allowed`
- `Toko Maju Jaya mewajibkan selfie, jadi absen belum bisa dikirim. Nyalakan izin kamera lalu coba lagi.` → `Toko Maju Jaya requires a selfie, so your clock-in can't be sent yet. Turn on camera permission and try again.`
- 1 `Ketuk ikon gembok di sebelah alamat aplikasi` → `Tap the lock icon next to the app address`
- 2 `Pilih Izin situs › Kamera` → `Choose Site permissions › Camera`
- 3 `Ubah ke Izinkan, lalu kembali ke sini` → `Change to Allow, then come back here`
- `Coba lagi` → `Try again`
- `Hubungi Admin` → `Contact Admin`

Note: steps are browser (web) instructions; APK variant should point to Android app settings (not drawn).

---

## 09.08 Kamera selfie — `64:8425` (EN `84:10196`)

Layout
- Kepala: ikon/x 20 (close) + `Absen masuk`
- Content pad16, gap12
  - Camera preview 358x460, radius 12, live front-camera video (mirrored), content aligned bottom-center, pb14
    - Face guide oval 230x300 (radius 115) at x64 y50, 2px dashed border white (raw white over photo — needs a token, e.g. on-photo overlay)
    - Time chip top-left (12,12): pad 4 8, radius 6, bg-surface, gap6: ikon/clock 13 + Mono 11 text-primary
    - Hint pill bottom-center: pad 5 10, radius 999, bg-inverse, 12 Medium text-inverse
  - Location card pad12, gap10, radius 10, 1px border-default: icon tile 32 radius 8 bg `status-green-bg` (ikon/mapPin 16) + title 14 Medium / sub 12 text-secondary
  - Spacer
  - Shutter (pb8, centered): ring 68 circle 3px border icon-primary, inner disc 54 bg-inverse

Strings (ID → EN)
- `Absen masuk` → `Clock in`
- `07.48 · jam server` → `07:48 · server time` (time from server)
- `Wajah terdeteksi · tahan sebentar` → `Face detected · hold still` (client-side face presence hint only)
- `Toko Pusat · dalam radius` → `Main Store · within radius`
- `24 m dari titik · akurasi 12 m` → `24 m from point · 12 m accuracy` (sample numbers)

States: outside radius → tile bg status-yellow-bg + text (see 09.10); no-face hint text not drawn. No gallery option.

---

## 09.09 Absen berhasil — `64:8455` (EN `84:10220`)

Layout (no header, no tab bar)
- Content pad 48 16 16 16, gap14, centered
  - Success badge 56 circle bg-inverse, ikon/check 26 inverse
  - Title 22 Medium; subtitle 14 text-secondary
  - Summary card pad12, gap12, radius 10, 1px border-default: selfie thumb 52 radius 8 + text (time Mono 22 text-primary; date line 13 text-secondary; gap2) + Lencana Hijau
  - Detail card: 4 rows h42, pad 0 14, justify between: label 14 text-secondary / value 14 text-primary
  - Spacer; Tombol Sekunder HP

Strings (ID → EN)
- `Absen masuk tercatat` → `Clock-in recorded`
- `Tepat waktu. Selamat bekerja, Rina.` → `On time. Have a good day, Rina.` (name sample)
- `07.48` → `07:48`; `Rab, 10 Des 2026 · jam server` → `Wed, 10 Dec 2026 · server time`
- Lencana Hijau `Hadir` → `Present`
- `Lokasi` / `Toko Pusat` → `Location` / `Main Store`
- `Jarak` / `24 m · dalam radius` → `Distance` / `24 m · within radius`
- `Shift` / `Pagi 08.00–17.00` → `Shift` / `Morning 08:00–17:00`
- `Foto` / `Tersimpan` → `Photo` / `Saved`
- `Kembali ke beranda` → `Back to home`

---

## 09.10 Absen · di luar lokasi — `64:8488` (EN `84:10249`)

Layout (same skeleton as 09.09)
- Badge 56 circle bg `status-yellow-bg`, ikon/triangle 26
- Title 22 Medium; subtitle 14 text-secondary
- Summary card (thumb 52 + Mono 22 time + date line + Lencana Kuning)
- Map card 358x150, radius 10, 1px border-default: Peta component bg-subtle, radius ellipse `chart-fill`, location pin ikon/mapPin at center, second pin = clock-in point (outside ellipse)
- Field `Catatan untuk Admin` + `(opsional)` (13 Regular text-secondary): text box h38
- Spacer; Tombol Primer HP

Strings (ID → EN)
- `Absen tercatat, di luar lokasi` → `Clock-in recorded, off-site`
- `Kamu absen 340 m dari Cabang Timur. Admin akan melihat tanda ini.` → `You clocked in 340 m from East Branch. Your Admin will see this flag.` (distance + location sample)
- `08.21` → `08:21`; `Rab, 10 Des 2026 · jam server` → `Wed, 10 Dec 2026 · server time`
- Lencana Kuning `Terlambat` → `Late`
- `Catatan untuk Admin` → `Note for Admin`; `(opsional)` → `(optional)`
- Value `Mampir ambil barang di agen dulu.` → `Stopped by the supplier to pick up stock first.` (sample input)
- `Kirim catatan & selesai` → `Send note & finish`

States: clock-in is already saved (server time); note is optional, button sends note (or just finishes if empty). Lencana reflects lateness (Hijau `Hadir` if on time).
