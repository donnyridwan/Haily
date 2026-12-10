# 03 Karyawan (Employees, admin laptop) 03.1–03.11 + 09.30–09.32 (employee phone profile) — Figma section `54:2993` (EN `84:2584`)

Notation: tokens without `--` (e.g. `text-secondary` = `var(--text-secondary)`). Sizes in px. Default text Inter 14/20 Regular `text-primary`. "Mono" = Space Mono Regular.
Admin shell (Sidebar w220 + main column header h50) is specified in `02-home.md`; here the active menu item is `Karyawan`. Header title 18 Medium (`Karyawan`) unless noted.
Common pieces used on these screens:
- Segment button (toolbar tab, "Segmen/…"): h32, pad 0 10 0 8, gap6, radius 8, bg-surface, 1px border; ikon 14 + label 14 + optional count 13 text-secondary. Active = border `icon-primary`, ikon icon-primary; inactive = border-default, ikon icon-secondary. Not a pill group: separate buttons gap8.
- Segmented control (inside forms, "Segmen"): track h34, pad3, gap2, radius 9, bg-muted; items h28 equal width, radius 7; active item bg-surface + shadow-xs, 14 Medium text-primary; inactive 14 Regular text-secondary.
- Filter chip: h28, pad 0 9 0 8, gap6, radius 7, bg-muted, 1px border-subtle, ikon 14 icon-secondary + 14 text-body (opens dropdown).
- Search box (toolbar): w240 h30, pad 0 9, gap7, radius 7, bg-surface, 1px border-default; ikon/search 14 + placeholder 14 `text-tertiary`.
- Tombol (all h32 unless noted, radius 8, shadow-xs, pad 0 11 0 9 with icon / 0 11 text-only, gap6, ikon 15, label 14):
  Primer = bg action-primary-bg, label Medium action-primary-text, ikon icon-inverse. Sekunder = bg-surface + 1px border-default, label Regular text-primary, ikon icon-primary. Bahaya = bg `status-red-text`, label Medium text-inverse, ikon icon-inverse. Hantu icon-only = 29x28 (pad 0 7), no bg/border, ikon 15 icon-secondary.
- Lencana (`34:895`): dot 7x7 radius 2 + 13 Regular text-body, gap6, no background. Colors: Hijau=status-green-text, Biru=status-blue-text, Kuning=status-yellow-text, Merah=status-red-text, Abu=icon-secondary.
- Avatar (table) 24 circle, initials 9 Medium text-body; bg cycles tint-red / tint-purple / tint-blue / status-yellow-bg / tint-green.
- Count pill "Jumlah": pad 2 6, radius 5, bg-muted, 1px border-subtle, 11 Medium text-body.
- Form field "Isian": column gap6; label 13 Medium (+ ` (opsional)` 13 Regular text-secondary, gap4); box h38, pad 0 10 0 11, gap8, radius 8, bg-surface, 1px border-default, value 14; leading ikon 15 icon-secondary (calendar/clock/paperclip) or trailing ikon/chevronDown 15 for selects; helper 12 text-secondary. Textarea box h88, pad 10 10 0 11, text top-aligned.
- Info note "Catatan": pad 10 12, gap8, radius 8, bg-subtle, 1px border-subtle, ikon 15 icon-secondary + 13 text-body. Warning variant: bg status-yellow-bg, no border, ikon/triangle + text in status-yellow-text.
- Dialog: radius 12 (card radius, not radius-dialog), bg-surface, 1px border-default, pad20, column gap16, shadow `0 16 40 rgb(0 0 0/.14), 0 1 3 rgb(0 0 0/.05)` (no token yet — add e.g. `--shadow-dialog`). Header row gap10: text column (title 17 Medium, subtitle 13 text-secondary, gap4) + close ikon/x 18 icon-secondary. Body column gap14. Actions row gap8 right-aligned. Scrim "Latar redup" covers full 1280x832 with `scrim`, centered dialog.
- Profile card (03.5–03.11): radius 10, 1px border-default, bg-surface; header h48, pad 0 16, gap8, bottom 1px border-subtle, ikon 16 icon-primary + title 15 Medium. Definition rows: label col w150 (w110 in right column) 14 text-secondary, value 14 text-primary, row gap16, rows gap10.

---

## 03.1 Karyawan · daftar — `54:1789` (EN `84:2585`) — 1280x832

Layout (main column, top to bottom)
- Header h50: `Karyawan` 18 Medium + count pill `46`; spacer; bell button
- Toolbar A h56, pad 0 20, gap8, bottom border-default: Segment `Aktif 44` (active, ikon/circleCheck) + Segment `Nonaktif 2` (ikon/userX); spacer; Tombol Primer `Tambah karyawan` (ikon/userPlus) w162
- Toolbar B h54, pad 0 20, gap8, bottom border-default: Search w240 `Cari nama`; divider 1x18 bg border-default; chip `Lokasi` (ikon/mapPin); chip `Status kerja` (ikon/layers); spacer; chip `Urutkan` (ikon/sort)
- Group header per location h40, pad 0 20, gap8, bg-muted, bottom border-default: ikon/chevronDown 14 (expanded) or chevronRight (collapsed) + ikon/building 15 + name 14 + count 13 text-secondary. Clicking toggles.
- Table (per group): header h38, pad 0 20, gap16, bottom border-subtle, labels 14 text-secondary. Rows h48, same paddings, bottom border-subtle.
  Columns: Nama flex (avatar 24 + name 14, gap8, ellipsis) | Jabatan w120 (14 text-primary) | Status kerja w110 (Lencana) | Tanggal masuk w140 (ikon/calendar 14 + 14 text-body, gap8) | Kontrak w170 (14 text-body; `–` when none) | Akun w150 (Lencana) | actions w16 (ikon/more 16 icon-secondary → row menu)
  - Contract ending soon (≤30 days): ikon/triangle 14 + text both `status-yellow-text`
  - Status kerja Lencana: Tetap=Abu, Kontrak=Biru, Harian=Abu, Magang=Abu
  - Akun Lencana: Aktif=Hijau, Aktif · Admin=Hijau, Undangan terkirim=Kuning, Belum diundang=Abu
- Second group `Cabang Timur 18` shown collapsed.
- Phone: table → cards (see 10-mobile-admin.md).

Strings (ID → EN)
- `Karyawan` → `Employees`; `46` (count)
- `Aktif` → `Active`; `Nonaktif` → `Inactive` (counts 44 / 2 dynamic)
- `Tambah karyawan` → `Add employee`
- `Cari nama` → `Search name`; `Lokasi` → `Location`; `Status kerja` → `Job type`; `Urutkan` → `Sort`
- Columns: `Nama` → `Name`; `Jabatan` → `Position`; `Status kerja` → `Job type`; `Tanggal masuk` → `Start date`; `Kontrak` → `Contract`; `Akun` → `Account`
- Job types: `Tetap` → `Permanent`; `Kontrak` → `Contract`; `Harian` → `Daily`; `Magang` → `Intern`
- Account states: `Aktif` → `Active`; `Aktif · Admin` → `Active · Admin`; `Undangan terkirim` → `Invite sent`; `Belum diundang` → `Not invited`
- `s/d 11 Jan 2027` → `until 11 Jan 2027` (date sample); `Berakhir 24 hari lagi` → `Ends in 24 days` (n sample); `–` (no contract)
- Sample: locations `Toko Pusat` → `Main Store`, `Cabang Timur` → `East Branch`; names Dewi Lestari, Rina Wulandari, Budi Santoso, Agus Pratama, Fajar Nugroho, Lukman Hakim, Bayu Firmansyah, Nur Aisyah, Siti Aminah; positions `Supervisor`, `Kasir` → `Cashier`, `Staf gudang` → `Warehouse staff`, `Kurir` → `Courier`, `Admin toko` → `Store admin`; dates (`3 Mar 2021`, `15 Mei 2024` → `15 May 2024`, `2 Okt 2025` → `2 Oct 2025`, `1 Agu 2023` → `1 Aug 2023`)

States: Active/Inactive segment = list filter. Empty → 03.2. Filters via chips (no "active filter" visual drawn; use chip with value like 04.1 `Lokasi: Semua`).

---

## 03.2 Karyawan · kosong — `54:2260` (EN `84:2813`) — 1280x832

Layout
- Same header (count pill `0`), Toolbar A (`Aktif 0`, `Nonaktif 0`, Tombol Primer `Tambah karyawan`), Toolbar B (search + chips) as 03.1
- Empty block fills rest: column gap12, centered both axes, pad-bottom 80
  - Icon tile 52x52 radius 14, bg-muted, ikon/users 24 icon-secondary
  - Title 17 Medium
  - Body w380, 14 text-secondary, centered
  - Actions (pad-top 6): Tombol Primer `Tambah karyawan` (ikon/userPlus)

Strings (ID → EN)
- `Belum ada karyawan` → `No employees yet`
- `Tambah karyawan, lalu kirim tautan undangan lewat WhatsApp supaya mereka bisa membuat kata sandi dan mulai absen.` → `Add employees, then send their invite link via WhatsApp so they can create a password and start clocking in.`
- `Tambah karyawan` → `Add employee`

---

## 03.3 Karyawan · tambah karyawan — `54:2435` (EN `84:2863`) — 1280x832

Layout: 03.1 list underneath; right side panel "Panel samping" w460, full height, anchored right.
- Panel: bg-surface, left 1px border-default, dialog shadow (see top). Column:
  - Header h56, pad 0 20, gap10, bottom border-default: title 16 Medium (flex) + ikon/x 18 icon-secondary (close)
  - Body pad20, column gap16 (scrolls):
    - Isian `Nama lengkap` (text)
    - Isian `Jabatan` (text)
    - Row gap12, two equal: Isian `Lokasi` (select, chevronDown) + Isian `Tanggal masuk` (date, leading ikon/calendar)
    - `Status kerja` label + Segmented control 4 items: Tetap / Kontrak / Harian / Magang (sample selected: Magang)
    - Isian `Nomor HP` + ` (opsional)`; helper below
    - Catatan (ikon/info)
  - Footer h64, pad 0 20, gap8, top border-default, right-aligned: Tombol Sekunder `Batal` + Tombol Primer `Simpan & buat undangan` (ikon/link)
- Figma's scrim layer is offset off-canvas here (list not dimmed). Suggest the same `scrim` over the list as dialogs; confirm with owner.
- Kontrak selected presumably reveals contract end date (not drawn).

Strings (ID → EN)
- `Tambah karyawan` → `Add employee`
- `Nama lengkap` → `Full name`; `Jabatan` → `Position`; `Lokasi` → `Location`; `Tanggal masuk` → `Start date`
- `Status kerja` → `Job type`: `Tetap` → `Permanent`, `Kontrak` → `Contract`, `Harian` → `Daily`, `Magang` → `Intern`
- `Nomor HP` → `Phone number`; `(opsional)` → `(optional)`
- `Dipakai untuk masuk. Bisa juga pakai email.` → `Used to sign in. Email works too.`
- `Foto, alamat, kontak darurat, dan rekening bisa dilengkapi nanti dari profil.` → `Photo, address, emergency contact and bank account can be added later from the profile.`
- `Batal` → `Cancel`; `Simpan & buat undangan` → `Save & create invite`
- Sample values: `Bayu Firmansyah`, `Kurir` → `Courier`, `Toko Pusat` → `Main Store`, `2 Okt 2025` → `2 Oct 2025`, `0877-3390-5521`

---

## 03.4 Karyawan · tautan undangan — `54:2731` (EN `84:3147`) — 1280x832

Layout: 03.1 list + scrim + Dialog w480 (centered; Figma at 400,254), h hug (~324).
- Header: title 17 Medium + subtitle 13 text-secondary + ikon/x
- Body gap14:
  - Link row h40, pad 0 4 0 12, gap8, radius 8, bg-subtle, 1px border-default: ikon/link 15 icon-secondary + URL Mono 13 text-primary (ellipsis) + spacer + Tombol Sekunder `Salin` (ikon/copy)
  - Tombol Sekunder full width `Kirim lewat WhatsApp` (ikon/message) — opens `wa.me` share with the link
  - Catatan with ikon/clock (expiry info)
- Actions: Tombol Primer `Selesai`
- On copy: show transient confirmation (not drawn; e.g. label → `Tersalin` / `Copied`, i18n).

Strings (ID → EN)
- `Undangan untuk Bayu Firmansyah` → `Invite for Bayu Firmansyah` (name dynamic)
- `Kirim tautan ini ke Bayu. Ia membuka tautan, membuat kata sandi, lalu langsung bisa absen.` → `Send this link to Bayu. He opens it, creates a password and can clock in right away.` (first name dynamic; EN pronoun "He" — consider neutral "They")
- `hris.tokomajujaya.id/u/b4Yf8Qm2` (sample URL, Mono)
- `Salin` → `Copy`; `Kirim lewat WhatsApp` → `Send via WhatsApp`
- `Berlaku 7 hari, sampai Rab, 17 Des 2026. Kamu bisa membuat tautan baru dari profil Bayu kapan saja.` → `Valid for 7 days, until Wed, 17 Dec 2026. You can create a new link from Bayu's profile anytime.` (date + name dynamic)
- `Selesai` → `Done`

---

## 03.5 Profil · data diri — `55:2653` (EN `84:3400`) — 1280x832

Layout (main column)
- Header h50: breadcrumb `Karyawan` 18 Regular text-secondary (link back) + ikon/chevronRight 14 icon-secondary + name 18 Medium; spacer; bell
- Profile band h92, pad 20 20 16 20, gap14, align center:
  - Avatar 56 circle bg tint-purple, initials 16 Medium text-body
  - Text column gap4 (flex): name 20 Medium; info row gap10: `Jabatan · Lokasi` 14 text-secondary + Lencana job type + Lencana account/SP status
  - Tombol Sekunder `Ubah data` (ikon/edit) + Tombol Sekunder icon-only 31x32 (ikon/more → menu: nonaktifkan etc.)
- Tabs toolbar h52, pad 0 20, gap8, bottom border-default: Segment `Data diri` (ikon/user) | `Dokumen & kontrak` (ikon/folder) + count | `SP` (ikon/flag) + count. Active here: Data diri.
- Content pad20, row gap16: left column flex (w664) gap16 + right column w340 gap16
  - Left card `Data kerja` (ikon/building), body pad16, rows: Nomor induk, Jabatan, Lokasi, Tanggal masuk, Status kerja
  - Left card `Data pribadi` (ikon/user), rows: Nomor HP, Tanggal lahir, Alamat, Kontak darurat, Rekening (masked)
  - Right card `Jatah cuti 2026` (ikon/sun) + header link `Ubah` 13 Medium + ikon/chevronRight 14; body pad16 gap10: big number 28 Medium + `dari 12 hari tersisa` 13 text-secondary (baseline row gap6); progress h6 radius 3 bg-muted, fill `chart-line` (remaining/total); caption 12 text-secondary
  - Right card `Akun` (ikon/smartphone), body pad16 gap10: rows (label w110) Status (Lencana), Masuk dengan, Terakhir absen; Tombol Sekunder full width `Atur ulang kata sandi` (ikon/key) → 03.11
  - Right card `Kehadiran Desember` (ikon/clock): stats row pad 14 16, 4 equal columns gap8, each value 18 Medium + label 12 text-secondary (gap2)

Strings (ID → EN)
- `Karyawan` → `Employees` (breadcrumb)
- `Ubah data` → `Edit details`
- Tabs: `Data diri` → `Personal info`; `Dokumen & kontrak` → `Documents & contract`; `SP` → `Warnings`
- `Data kerja` → `Employment`: `Nomor induk` → `Employee ID`; `Jabatan` → `Position`; `Lokasi` → `Location`; `Tanggal masuk` → `Start date`; `Status kerja` → `Job type`
- `Data pribadi` → `Personal`: `Nomor HP` → `Phone number`; `Tanggal lahir` → `Date of birth`; `Alamat` → `Address`; `Kontak darurat` → `Emergency contact`; `Rekening` → `Bank account`
- `Jatah cuti 2026` → `2026 leave allowance` (year dynamic); `Ubah` → `Edit`; `dari 12 hari tersisa` → `of 12 days left`; `Terpakai 3 hari · reset 1 Jan 2027` → `3 days used · resets 1 Jan 2027`
- `Akun` → `Account`; `Status` → `Status`; `Masuk dengan` → `Signs in with`; `Terakhir absen` → `Last clock-in`; `Hari ini, 07.52` → `Today, 07:52`; `Atur ulang kata sandi` → `Reset password`
- `Kehadiran Desember` → `December attendance` (month dynamic); `Hadir` → `Present`; `Terlambat` → `Late`; `Alfa` → `Unexcused`; `Lembur` → `Overtime`; `2 j` → `2 h`
- Lencana: `Kontrak` → `Contract` (Biru); `Aktif` → `Active` (Hijau)
- Sample: Rina Wulandari / RW, `Kasir · Toko Pusat` → `Cashier · Main Store`, `KRY-004` → `EMP-004`, `12 Januari 2023` → `12 January 2023`, `Kontrak · sampai 11 Januari 2027` → `Contract · until 11 January 2027`, `0813-8820-4471`, `4 Juni 1999` → `4 June 1999`, `Jl. Melati No. 8, Bekasi Timur`, `Sri Wahyuni (ibu) · 0812-5521-0090` → `Sri Wahyuni (mother) · …`, `BCA 2231 •••• · a.n. Rina Wulandari` → `BCA 2231 •••• · Rina Wulandari`, numbers 9/12/3, 7/1/0

---

## 03.6 Profil · dokumen & kontrak — `55:2947` (EN `84:3551`) — 1280x832

Layout: same header, profile band, tabs (active `Dokumen & kontrak`); right column identical to 03.5.
- Left column gap16:
  - Warning Catatan (yellow variant, h56): contract-ending notice
  - Card `Dokumen` (ikon/folder) + count pill `3` + spacer + Tombol Primer h30 `Unggah dokumen` (ikon/upload) → 03.7
    - Table header h38, pad 0 20, gap16, bottom border-subtle; rows h56. Columns: Dokumen flex (ikon/file or ikon/image 14 icon-secondary + filename 14) | Jenis w100 (14 text-body) | Berlaku w170 (range 14 text-primary + sub 12 text-secondary; `–` 14 text-tertiary) | Diunggah w96 (14 text-secondary) | actions w56 right: Hantu ikon/download + Hantu ikon/more
- Contract notice appears from 30 days before end (rule) — the note text says so.

Strings (ID → EN)
- `Kontrak kerja berakhir 11 Jan 2027 (32 hari lagi). Pengingat muncul di Beranda sejak 30 hari sebelum berakhir.` → `Employment contract ends 11 Jan 2027 (in 32 days). A reminder appears on Home from 30 days before it ends.` (date + n dynamic)
- `Dokumen` → `Documents`; `Unggah dokumen` → `Upload document`
- Columns: `Dokumen` → `Documents`; `Jenis` → `Type`; `Berlaku` → `Valid`; `Diunggah` → `Uploaded`
- Types: `Kontrak kerja` → `Employment contract`; `KTP` → `ID card`; `Ijazah` → `Diploma`
- `Berakhir 32 hari lagi` → `Ends in 32 days`
- Sample: `Kontrak PKWT 2026.pdf` → `Fixed-term contract 2026.pdf`, `KTP Rina.jpg` → `Rina ID card.jpg`, `Ijazah SMK.pdf` → `Vocational diploma.pdf`, `12 Jan 2026 – 11 Jan 2027`, `12 Jan 2023`

---

## 03.7 Profil · unggah dokumen — `55:3566` (EN `84:3854`) — 1280x832

Layout: 03.6 + scrim + Dialog w500 (Figma 390,160), h~512.
- Header: `Unggah dokumen` + subtitle + ikon/x
- Body gap14:
  - Drop zone "Area unggah" h106, pad 18 16, column gap6, centered, radius 10, bg-subtle, 1px dashed border-default: ikon/upload 20 icon-secondary + filename 14 Medium + `size · ganti file` 12 text-secondary (selected state; empty state would show prompt — not drawn)
  - Isian `Jenis dokumen` (select)
  - Row gap12: Isian `Mulai` (date) + Isian `Berakhir` (date) — only for type Kontrak kerja
  - Helper 12 text-secondary
  - Isian `Catatan (opsional)` (text)
- Actions: Tombol Sekunder `Batal` + Tombol Primer `Unggah` (ikon/upload)

Strings (ID → EN)
- `Unggah dokumen` → `Upload document`
- `Untuk Rina Wulandari. Rina bisa melihat dan mengunduh dokumen ini.` → `For Rina Wulandari. Rina can view and download this document.` (name dynamic)
- `412 KB · ganti file` → `412 KB · replace file` (size sample)
- `Jenis dokumen` → `Document type`; `Kontrak kerja` → `Employment contract`
- `Mulai` → `Start`; `Berakhir` → `End`
- `Tanggal hanya muncul untuk jenis Kontrak kerja.` → `Dates only appear for the Employment contract type.`
- `Catatan` → `Note`; `(opsional)` → `(optional)`
- `Batal` → `Cancel`; `Unggah` → `Upload`
- Sample: `Kontrak PKWT 2027.pdf` → `Fixed-term contract 2027.pdf`, `12 Jan 2027`, `11 Jan 2028`, `Perpanjangan kontrak 1 tahun` → `1-year contract extension`

---

## 03.8 Profil · SP — `55:3284` (EN `84:3720`) — 1280x832

Layout: header/band/tabs as 03.5 for Agus Pratama (avatar bg status-yellow-bg); band Lencana `Kontrak` (Biru) + `SP1 aktif` (Kuning); tabs active `SP` count `2`; right column as 03.5 (sample values differ).
- Left column gap16:
  - Row h32: `Riwayat surat peringatan` 15 Medium; spacer; Tombol Primer `Terbitkan SP` (ikon/flag) → 03.9
  - SP card (radius 10, 1px border-default, pad16, column gap10):
    - Top row gap8: level chip "Tingkat" pad 2 8, radius 5, bg `bg-inverse`, `SP1` 12 Medium text-inverse + Lencana status + spacer + `Terbit <date>` 13 text-secondary
    - Reason 14 text-primary
    - Info row gap14: ikon/calendar 14 + validity 13 text-body; ikon/paperclip 14 + attachment filename 13 text-body (link, only if attached)
  - Status: Aktif = Kuning; Kedaluwarsa = Abu (expired card shows `Berakhir <date>` and no attachment)
  - Catatan (ikon/info)
- Empty state (no SP): not drawn; tab count `0` in 03.5.

Strings (ID → EN)
- `SP1 aktif` → `Warning 1 active`
- `Riwayat surat peringatan` → `Warning letter history`; `Terbitkan SP` → `Issue warning`
- `SP1` / `SP2` / `SP3` → `Warning 1` / `Warning 2` / `Warning 3` (chip text)
- `Aktif` → `Active`; `Kedaluwarsa` → `Expired`
- `Terbit 3 Des 2026` → `Issued 3 Dec 2026`
- `Berlaku sampai 3 Jun 2027 (6 bulan)` → `Valid until 3 Jun 2027 (6 months)`; `Berakhir 10 Sep 2025` → `Ended 10 Sep 2025`
- `SP tidak memotong gaji dan tidak butuh persetujuan. Agus melihat SP ini di menu Profil aplikasinya.` → `Warnings don't reduce pay and need no approval. Agus sees this warning in the Profile menu of his app.` (name dynamic)
- Sample: reasons `Terlambat 6 kali dalam November tanpa kabar.` → `Late 6 times in November without notice.`; `Tidak hadir 2 hari tanpa kabar.` → `Absent 2 days without notice.`; file `SP1-Agus-Des2026.pdf` → `Warning1-Agus-Dec2026.pdf`; `Kemarin, 08.12` → `Yesterday, 08:12`; `0821-7765-0012`; leave 10/12, `Terpakai 2 hari`

---

## 03.9 Profil · terbitkan SP — `55:3796` (EN `84:4067`) — 1280x832

Layout: 03.8 + scrim + Dialog w500 (Figma 390,163), h~506.
- Header: title (name dynamic) + subtitle + ikon/x
- Body gap14:
  - `Tingkat` label + Segmented control 3 items SP1 / SP2 / SP3 (sample: SP2 selected)
  - Row gap12: Isian `Tanggal terbit` (date) + Isian `Masa berlaku` (select, e.g. `6 bulan`) with helper below `Sampai <date>` (computed)
  - Isian `Alasan` textarea h88 (required)
  - Isian `Lampiran surat (opsional)`: box with ikon/paperclip + `Pilih file` (file picker)
- Actions: Tombol Sekunder `Batal` + Tombol Primer `Terbitkan SP` (ikon/flag)

Strings (ID → EN)
- `Terbitkan SP untuk Agus Pratama` → `Issue a warning to Agus Pratama`
- `Agus mendapat pemberitahuan di aplikasi setelah SP diterbitkan.` → `Agus gets an in-app notification once the warning is issued.`
- `Tingkat` → `Level`; `SP1/SP2/SP3` → `Warning 1/2/3`
- `Tanggal terbit` → `Issue date`; `Masa berlaku` → `Validity`; `6 bulan` → `6 months`; `Sampai 10 Jun 2027` → `Until 10 Jun 2027`
- `Alasan` → `Reason`; `Lampiran surat` → `Letter attachment`; `(opsional)` → `(optional)`; `Pilih file` → `Choose file`
- `Batal` → `Cancel`; `Terbitkan SP` → `Issue warning`
- Sample: `10 Des 2026`, `Kembali terlambat 4 kali di Desember setelah SP1.` → `Late again 4 times in December after Warning 1.`

---

## 03.10 Profil · nonaktifkan — `55:3989` (EN `84:4250`) — 1280x832

Layout: 03.5 + scrim + Dialog w460 (Figma 410,218), h~396. Opened from profile ikon/more menu.
- Header: title (question) + subtitle + ikon/x
- Body gap14:
  - Consequences list column gap8: 3 rows, each ikon/check 15 icon-secondary + 14 text-body (gap8, wraps)
  - Isian `Tanggal keluar` (date)
  - Isian `Alasan (opsional)` (text)
- Actions: Tombol Sekunder `Batal` + Tombol Bahaya `Nonaktifkan` (ikon/userX)

Strings (ID → EN)
- `Nonaktifkan Rina Wulandari?` → `Deactivate Rina Wulandari?`
- `Data Rina tetap tersimpan, tetapi akunnya tidak bisa masuk lagi.` → `Rina's data stays saved, but her account can no longer sign in.`
- `Tidak muncul di rekap kehadiran dan periode gaji berikutnya` → `Won't appear in attendance summaries or future pay periods`
- `Riwayat absen, slip, dokumen, dan SP tetap bisa dilihat Admin` → `Attendance history, payslips, documents and warnings remain visible to Admins`
- `Bisa diaktifkan lagi kapan saja dari tab Nonaktif` → `Can be reactivated anytime from the Inactive tab`
- `Tanggal keluar` → `Leaving date`; `Alasan` → `Reason`; `(opsional)` → `(optional)`
- `Batal` → `Cancel`; `Nonaktifkan` → `Deactivate`
- Sample: `31 Des 2026` → `31 Dec 2026`; `Mengundurkan diri` → `Resigned`

---

## 03.11 Profil · atur ulang kata sandi — `55:4189` (EN `84:4437`) — 1280x832

Layout: 03.5 + scrim + Dialog w480 (Figma 400,263), h~306. Same structure as 03.4:
- Link row (bg-subtle, 1px border-default, h40): ikon/key 15 icon-secondary + URL Mono 13 + Tombol Sekunder `Salin` (ikon/copy)
- Tombol Sekunder full width `Kirim lewat WhatsApp` (ikon/message)
- Catatan with ikon/clock
- Actions: Tombol Primer `Selesai`
- Per copy: old password keeps working until the employee sets a new one via the link.

Strings (ID → EN)
- `Tautan atur ulang kata sandi` → `Password reset link`
- `Kirim ke Rina. Ia membuka tautan dan membuat kata sandi baru.` → `Send it to Rina. She opens the link and creates a new password.`
- `hris.tokomajujaya.id/r/x8Lm2Pq` (sample URL)
- `Salin` → `Copy`; `Kirim lewat WhatsApp` → `Send via WhatsApp`
- `Berlaku 7 hari. Kata sandi lama langsung tidak bisa dipakai setelah Rina membuat yang baru.` → `Valid for 7 days. The old password stops working as soon as Rina creates a new one.`
- `Selesai` → `Done`

---

# Employee phone — Profil (09.30–09.32), section `63:8668` (EN `84:9888`)

Phone notation as in `09a-mobile-employee-basics.md` (status bar is a mock; Tab Bar Karyawan; sub-page header h52 with ikon/arrowLeft 20 + title 17 Medium).

## 09.30 Profil — `67:9230` (EN `84:11190`) — 390x844

Layout
- Header h52, pad 0 16, bottom border-default: `Profil` 20 Medium (flex) + bell 32 (ikon/bell 20, red dot 7 at 19,5)
- Content pad16, column gap12:
  - Identity row gap12: avatar 52 circle bg tint-purple (initials 16 Medium text-body) + column gap3: name 18 Medium, `Jabatan · Lokasi` 13 text-secondary
  - Menu card (radius 10, border-default): 4 rows h50, pad 0 14, gap12, dividers border-subtle: ikon 17 icon-primary + label 14 (flex) + meta 13 text-secondary + ikon/chevronRight 14 icon-secondary
    - ikon/folder `Dokumen saya` · `3 dokumen` → 09.31; ikon/flag `Surat peringatan` · `Tidak ada` → 09.32; ikon/megaphone `Pengumuman` · `1 baru`; ikon/key `Ubah kata sandi` (no meta)
  - Data card pad14, column gap10: title `Data diri` 14 Medium; 5 rows gap10 (label w110 13 text-secondary + value 13); footer 12 text-secondary
  - Spacer flex; Tombol Sekunder full width h44 `Keluar`, ikon/logout + label in `status-red-text`
- Tab Bar Karyawan, active `Profil`

Strings (ID → EN)
- `Profil` → `Profile`
- `Dokumen saya` → `My documents`; `3 dokumen` → `3 documents` (plural)
- `Surat peringatan` → `Warning letters`; `Tidak ada` → `None`
- `Pengumuman` → `Announcements`; `1 baru` → `1 new`
- `Ubah kata sandi` → `Change password`
- `Data diri` → `Personal info`: `Nomor induk` → `Employee ID`; `Tanggal masuk` → `Start date`; `Status kerja` → `Job type`; `Nomor HP` → `Phone number`; `Rekening` → `Bank account`
- `Kontrak s/d 11 Jan 2027` → `Contract until 11 Jan 2027`
- `Ada yang salah? Minta Admin untuk mengubahnya.` → `Something wrong? Ask your Admin to change it.`
- `Keluar` → `Sign out`
- Sample: Rina Wulandari, `Kasir · Toko Pusat` → `Cashier · Main Store`, `KRY-004` → `EMP-004`, `12 Jan 2023`, `0813-8820-4471`, `BCA 2231 ••••`

## 09.31 Profil · dokumen saya — `67:9340` (EN `84:11253`) — 390x844

Layout (no tab bar)
- Sub-page header: ikon/arrowLeft + `Dokumen saya`
- Content pad16, gap12:
  - Warning Catatan (yellow variant, ikon/triangle) — only when contract ends within 30 days
  - Card list: rows h60, pad 0 14, gap12, dividers border-subtle: icon tile 32 radius 8 bg-muted (ikon/file 16 `status-red-text` for PDF, ikon/image 16 icon-secondary for images) + column gap2 (filename 14, meta 12 text-secondary) + ikon/download 16 icon-secondary (tap row = download/view)
- Empty state not drawn.

Strings (ID → EN)
- `Dokumen saya` → `My documents`
- `Kontrak kerjamu berakhir 11 Jan 2027. Hubungi Admin soal perpanjangan.` → `Your employment contract ends 11 Jan 2027. Contact your Admin about an extension.`
- Meta: `Kontrak kerja · 12 Jan 2026 – 11 Jan 2027` → `Employment contract · 12 Jan 2026 – 11 Jan 2027`; `KTP · Diunggah 12 Jan 2023` → `ID card · Uploaded 12 Jan 2023`; `Ijazah · Diunggah 12 Jan 2023` → `Diploma · Uploaded 12 Jan 2023`
- Sample files: `Kontrak PKWT 2026.pdf` → `Fixed-term contract 2026.pdf`; `KTP Rina.jpg` → `Rina ID card.jpg`; `Ijazah SMK.pdf` → `Vocational diploma.pdf`

## 09.32 Profil · surat peringatan — `67:9399` (EN `84:11285`) — 390x844

Layout (no tab bar)
- Sub-page header: ikon/arrowLeft + `Surat peringatan`
- Content pad16, gap12:
  - SP card pad14, column gap8, radius 10, border-default:
    - Top row gap8: level chip (pad 2 8, radius 5, bg-inverse, `SP1` 12 Medium text-inverse) + Lencana (Aktif=Kuning / Kedaluwarsa=Abu) + spacer + date 12 text-secondary
    - Reason 14
    - Validity row gap6: ikon/calendar 13 + 13 text-body
    - Attachment row (active SP only) h36, pad 8 10, gap8, radius 8, 1px border-default: ikon/file 15 status-red-text + filename 13 (flex) + ikon/download 15 icon-secondary
  - Catatan (ikon/info)
- Empty state: 09.30 shows `Tidak ada`; no list drawn.

Strings (ID → EN)
- `Surat peringatan` → `Warning letters`
- `SP1` → `Warning 1`; `Aktif` → `Active`; `Kedaluwarsa` → `Expired`
- `Berlaku sampai 3 Jun 2027` → `Valid until 3 Jun 2027` (EN Figma frame left this untranslated — use 03.8 wording)
- `Berakhir 10 Sep 2025` → `Ended 10 Sep 2025`
- `SP otomatis kedaluwarsa setelah masa berlakunya lewat. SP tidak memotong gaji.` → `Warnings expire automatically after their validity period. Warnings don't reduce pay.`
- Sample: `3 Des 2026`, `10 Mar 2025`, reasons and `SP1-Agus-Des2026.pdf` as in 03.8
