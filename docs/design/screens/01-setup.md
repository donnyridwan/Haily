# 01 Masuk & setup (Sign in & setup) — Figma section `52:1817` (EN `84:856`)

Notation: tokens written without `--` prefix are CSS vars (`text-secondary` = `var(--text-secondary)`). Sizes in px.
Text default = Inter 14/20 Regular `text-primary`. "Mono" = Space Mono Regular (`--font-mono`).
Labels = 13/18 Medium `text-primary`. Helper text = 12/16 `text-secondary`. Input box = h40, pad 0 12, gap 8, radius-md (8), bg-surface, 1px border-default; focused box = 1px border `icon-primary`.
Buttons in these frames are plain frames named `Tombol/...` (match Tombol component): Primer = bg action-primary-bg, text action-primary-text 14 Medium, shadow-xs; Sekunder = bg-surface + 1px border-default + shadow-xs, text 14 Regular; Hantu = no bg/border, text 14 Regular `text-body`. Size md = h36 pad 0 14 0 12 radius 8; sm = h32; lg = h40/h44.
`Latar titik` = dot-pattern background component (`76:9481`), 1280x832.

---

## 01.1 Masuk — `76:9485` (EN `84:857`) — 1280x832 laptop

Layout
- Page: bg-subtle, Latar titik full-bleed, content centered (column, center/center)
  - Card "Kartu masuk": w420, pad 36 36 30 36, column gap20, items center, radius 18, bg-surface, 1px border-default, shadow (0 1 1.5 /4% + 0 20 24 /8%)
    - Business logo: 48x48, radius 12, bg accent-brand, initials 16 Medium text-inverse
    - Title block (column gap6, centered): title 22 Medium; subtitle 14 text-secondary
    - Fields (column gap14, full width): each = label + box (gap6)
      - Box 1: ikon/smartphone 15 + value
      - Box 2: ikon/lock 15 + masked value + ikon/eye 15 (show/hide toggle)
    - Primary button full width, h44, radius 10
    - Forgot row: ikon/key 13 + 12 text-secondary, gap6
  - Footer (pt24, gap6): ikon/lock 13 + 12 text-secondary

Strings (ID → EN)
- `TM` → `TM` (sample: business initials)
- `Masuk ke Toko Maju Jaya` → `Sign in to Toko Maju Jaya` (business name = sample)
- `Pakai nomor HP atau email yang didaftarkan Admin.` → `Use the phone number or email your Admin registered.`
- `Nomor HP atau email` → `Phone number or email`
- `0812-1111-2233` (sample value)
- `Kata sandi` → `Password`
- `Masuk` → `Sign in`
- `Lupa kata sandi? Minta Admin membuat tautan atur ulang.` → `Forgot your password? Ask your Admin for a reset link.`
- `Data tersimpan di server milik Toko Maju Jaya · hris.tokomajujaya.id` → `Data is stored on Toko Maju Jaya's own server · hris.tokomajujaya.id` (name + host = sample, from server config)

Components / inputs / states
- Input identifier: text (tel/email), autocomplete username. Input password: type password, eye toggles visibility.
- Tombol Primer lg (full width). No error state drawn on laptop (see 09.02 for error style).

---

## Shared setup shell (01.2–01.7) — 1280x832

- Root: row, bg-surface
  - Left "Rel langkah": w340, full height, pad 28, column, bg-subtle, right 1px border-default, overflow hidden; Latar titik placed bottom (offset top 532, left -40)
    - Brand row (gap9, center): 28x28 radius 8 bg-inverse tile with ikon/building 15 (inverse) + `HRIS UMKM` 15 Medium
    - Intro (pt40 pb28, gap6): title 20 Medium; desc 13/18 text-secondary
    - Step list (column, no gap). Each step: row gap12
      - Marker col w28: circle 28 radius 14 + vertical line 1.5x26 (none after step 6)
      - Text (pt4, gap1): title 14 + optional `Wajib` chip (bg-muted, radius 4, pad 0 6, 10 Medium text-secondary); sub 12 text-tertiary
      - States: done = circle action-primary-bg with ikon/check 14 (inverse), line action-primary-bg, title 14 Regular text-primary; current = circle action-primary-bg, number Mono 12 text-inverse, title 14 Medium text-primary; upcoming = circle bg-surface + 1px border-default, number Mono 12 text-secondary, title 14 Regular text-secondary; line border-default
    - Spacer (flex 1)
    - Footer (gap8): ikon/lock 13 + 12 text-secondary
  - Right "Utama": flex 1, column
    - Top bar h64, pad 0 32, gap14, center: progress = 6 segments 28x4 radius 2 gap4 (done/current `icon-primary`, rest `border-default`); counter `n/6` Mono 12 text-secondary; spacer; Tombol Hantu sm `Simpan & lanjut nanti` (text-body)
    - Content "Isi": flex 1, pt20, centered; column "Kolom" w520, gap32
      - Heading (gap8): step tag Mono 11 text-secondary uppercase (pb6); title 28 Medium; desc 14 text-secondary
      - Fields: column gap16
    - Action bar h72, pad 0 32, gap8, top 1px border-subtle: [Kembali (Sekunder md, ikon/arrowLeft)] spacer [Lewati dulu (Hantu md)] [Lanjut (Primer md, ikon/arrowRight trailing)]

Shell strings (ID → EN)
- `HRIS UMKM` → `SME HRIS`
- `Siapkan HRIS-mu` → `Set up your HRIS`
- `Sekitar 5 menit. Langkah 3–6 bisa dilewati dan diatur nanti dari Beranda.` → `About 5 minutes. Steps 3–6 can be skipped and set up later from Home.`
- Steps (title / sub):
  1 `Usaha` / `Nama, logo, zona waktu` → `Business` / `Name, logo, time zone`
  2 `Akun Admin` / `Cara kamu masuk` → `Admin account` / `How you sign in`
  3 `Lokasi` / `Titik & radius absen` → `Location` / `Clock-in point & radius`
  4 `Jam kerja` / `Hari, jam, toleransi` → `Work hours` / `Days, hours, grace period`
  5 `Cuti` / `Jatah & jenis izin` → `Leave` / `Allowance & leave types`
  6 `Karyawan` / `Undang lewat tautan` → `Employees` / `Invite by link`
- `Wajib` (steps 1–2) → `Required`
- `Semua bisa diubah lagi di Pengaturan.` → `Everything can be changed later in Settings.`
- `Simpan & lanjut nanti` → `Save & finish later`
- `LANGKAH {n} DARI 6` → `STEP {n} OF 6`; optional steps append ` · OPSIONAL` → ` · OPTIONAL`
- `Kembali` → `Back`; `Lewati dulu` → `Skip for now` (steps 3–6 only); `Lanjut` → `Continue`

---

## 01.2 Setup 1 · Usaha — `80:9606` (EN `84:886`)

Layout (in shell; step 1 current; progress 1/6; action bar has only `Lanjut`, no Kembali/Lewati)
- Field "Nama usaha": box focused (border icon-primary)
- Field "Logo" + `(opsional)` (13 Regular text-secondary, gap4)
  - Upload box: 1px dashed border-default, radius 10, pad 12, row gap14, center
    - Logo preview 48x48 radius 10 bg accent-brand, `TM` 16 Medium text-inverse
    - Text (gap2): filename 13 Medium; hint 12 text-secondary
    - Tombol Sekunder sm (h32, pad 0 14 0 12) ikon/upload 15 + `Ganti`
- Field "Zona waktu": select box, value + ikon/chevronDown 15; helper below

Strings (ID → EN)
- `LANGKAH 1 DARI 6` → `STEP 1 OF 6`
- `Kenalkan usahamu` → `Tell us about your business`
- `Nama dan logo tampil di aplikasi karyawan dan di setiap slip gaji.` → `Your name and logo appear in the employee app and on every payslip.`
- `Nama usaha` → `Business name`; value `Toko Maju Jaya` (sample)
- `Logo` → `Logo`; `(opsional)` → `(optional)`
- `logo-tmj.png` (sample filename)
- `PNG atau JPG, maks. 2 MB` → `PNG or JPG, max 2 MB`
- `Ganti` → `Replace`
- `Zona waktu` → `Time zone`; value `WIB · Jakarta (GMT+7)` → same (default)
- `Jam absen memakai jam server sesuai zona ini.` → `Clock-in times use the server clock in this time zone.`

Inputs/states: name text (required); logo file input accept png/jpg ≤2 MB, empty state not drawn (presumably upload button without preview); time zone select (WIB/WITA/WIT), default WIB.

---

## 01.3 Setup 2 · Akun Admin — `80:9764` (EN `84:1009`)

Layout (step 1 done, step 2 current; progress 2/6; actions: Kembali + Lanjut, no Lewati)
- Field `Nama lengkap`
- Field `Nomor HP atau email` + helper
- Row gap12: `Kata sandi` | `Ulangi kata sandi` (each half, box with masked value + ikon/eye 15)
- Toggle card "Juga karyawan": radius 10, 1px border-default, pad 12 14, row gap12; text (title 14 Medium, desc 13 text-secondary, gap2); switch on right
  - Switch (Sakelar): 34x20 radius 10, on = bg action-primary-bg, knob 16 bg-surface; off = bg-active

Strings (ID → EN)
- `LANGKAH 2 DARI 6` → `STEP 2 OF 6`
- `Buat akun Admin` → `Create the Admin account`
- `Akun pertama otomatis jadi Admin. Kamu bisa menambah Admin lain nanti.` → `The first account is automatically an Admin. You can add more Admins later.`
- `Nama lengkap` → `Full name`; value `Hendra Wijaya` (sample)
- `Nomor HP atau email` → `Phone number or email`; value `0812-1111-2233` (sample)
- `Dipakai untuk masuk dari laptop maupun HP.` → `Used to sign in from a laptop or phone.`
- `Kata sandi` → `Password`; `Ulangi kata sandi` → `Confirm password`
- `Saya juga ikut absen` → `I also clock in`
- `Kamu bisa absen dan ajukan cuti lewat tampilan “Akun saya”.` → `You can clock in and request leave from the “My account” view.`

Inputs/states: password + confirm (type password, eye toggle); switch default ON in design.

---

## 01.4 Setup 3 · Lokasi — `80:9924` (EN `84:1140`)

Layout (steps 1–2 done, 3 current; progress 3/6; actions: Kembali, Lewati dulu, Lanjut)
- Row gap12: `Nama lokasi` | `Alamat` (box with leading ikon/search 15 = address search)
- Map "Peta": 520x190, radius 10, 1px border-default, bg-subtle map illustration (roads), radius ellipse filled `chart-fill`, center pin ikon/mapPin
- Radius field (gap8): label row (justify between) `Radius absen` + value Mono 13 `100 m`
  - Slider: track h4 radius 2 bg-active; filled part icon-primary; thumb 18 circle bg-surface 1px border icon-primary + shadow
  - Helper 12 text-secondary

Strings (ID → EN)
- `LANGKAH 3 DARI 6 · OPSIONAL` → `STEP 3 OF 6 · OPTIONAL`
- `Tentukan lokasi absen` → `Set your clock-in location`
- `Karyawan dianggap di lokasi kalau absen di dalam radius ini.` → `Employees count as on-site when they clock in within this radius.`
- `Nama lokasi` → `Location name`; value `Toko Pusat` → `Main Store` (sample)
- `Alamat` → `Address`; value `Jl. Raya Bekasi No. 12` (sample)
- `Radius absen` → `Clock-in radius`; `100 m` (default value)
- `Absen di luar radius tetap tercatat dan diberi tanda untuk Admin.` → `Clock-ins outside the radius are still recorded and flagged for the Admin.`

Inputs/states: map is draggable pin (lat/lng); slider range (design shows 100 m at ~20% of track).

---

## 01.5 Setup 4 · Jam kerja — `80:10090` (EN `84:1266`)

Layout (step 4 current; progress 4/6; actions Kembali/Lewati/Lanjut)
- Work days (label + row gap6 of 7 equal toggle chips h36 radius 8, 13 Medium): selected = bg action-primary-bg + text-inverse; unselected = bg-surface 1px border-default text-secondary
- Row gap12: `Jam masuk` | `Jam pulang` (box with ikon/clock 15 + time)
- Row gap12: `Istirahat` | `Toleransi terlambat` (box: number + unit suffix text-secondary); grace box shown focused (border icon-primary)
- Day summary "Ringkas hari": bg-subtle, radius 10, pad 14 14 12 14, gap8
  - Timeline bar h10 radius 5 bg-active; segments: work action-primary-bg (~82%), grace `status-yellow-text` (7px), break bg-active
  - 3 labels row (left/center/right), Mono 10 text-secondary

Strings (ID → EN)
- `LANGKAH 4 DARI 6 · OPSIONAL` → `STEP 4 OF 6 · OPTIONAL`
- `Atur jam kerja` → `Set work hours`
- `Dipakai untuk menandai terlambat dan pulang cepat. Bisa diganti per karyawan atau pakai jadwal shift nanti.` → `Used to flag late arrivals and early departures. Can be changed per employee or replaced with shifts later.`
- `Hari kerja` → `Work days`
- `Sen Sel Rab Kam Jum Sab Min` → `Mon Tue Wed Thu Fri Sat Sun` (default Mon–Sat selected)
- `Jam masuk` → `Start time`; `08.00` → `08:00`
- `Jam pulang` → `End time`; `17.00` → `17:00`
- `Istirahat` → `Break`; `60` + `menit` → `60` + `min`
- `Toleransi terlambat` → `Late grace period`; `10` + `menit` → `10` + `min`
- `08.00 masuk` → `08:00 start`; `batas telat 08.10` → `late after 08:10`; `17.00 pulang` → `17:00 end` (computed from inputs)

Note: ID uses `HH.MM` (dot), EN uses `HH:MM`. Time inputs: type time; numeric inputs for minutes.

---

## 01.6 Setup 5 · Cuti — `80:10281` (EN `84:1424`)

Layout (step 5 current; progress 5/6)
- Row gap12: `Cuti tahunan` (number + suffix `hari / tahun`) | `Mulai bisa dipakai` (select + ikon/chevronDown)
- `Jenis pengajuan yang aktif` label + list card (radius 10, 1px border-default); rows h48 pad 0 14 gap12, divider 1px border-subtle
  - Row: icon tile 28 radius 7 bg-muted with ikon 14; text (title 13 Medium, sub 12 text-secondary); switch
  - Rows: sun/Cuti tahunan ON, heart/Sakit ON, calendar/Izin ON, clock/Lembur OFF
- Row gap10: `Sisa cuti hangus di akhir tahun` 13 text-body + switch OFF

Strings (ID → EN)
- `LANGKAH 5 DARI 6 · OPSIONAL` → `STEP 5 OF 6 · OPTIONAL`
- `Jatah cuti & izin` → `Leave allowance & types`
- `Saldo cuti dihitung otomatis. Karyawan bisa melihat sisanya sendiri di HP.` → `Leave balances are calculated automatically. Employees can see what's left on their phone.`
- `Cuti tahunan` → `Annual leave`; `12` `hari / tahun` → `days / year` (default 12)
- `Mulai bisa dipakai` → `Available from`; `Setelah 3 bulan` → `After 3 months`
- `Jenis pengajuan yang aktif` → `Active request types`
- `Memotong saldo cuti` → `Deducted from leave balance`
- `Sakit` → `Sick`; `Wajib lampirkan surat dokter` → `Doctor's note required`
- `Izin` → `Personal leave`; `Tidak memotong saldo, bisa potong gaji` → `Not deducted from balance, may reduce pay`
- `Lembur` → `Overtime`; `Diajukan karyawan, disetujui Admin` → `Requested by employee, approved by Admin`
- `Sisa cuti hangus di akhir tahun` → `Unused leave expires at year end`

---

## 01.7 Setup 6 · Karyawan pertama — `80:10488` (EN `84:1579`)

Layout (step 6 current; progress 6/6; final button replaces Lanjut)
- Invite table card (radius 10, 1px border-default)
  - Header h34, bg-subtle, bottom 1px border-subtle, pad 0 14, gap12; cols: Nama w170 | Nomor HP w150 | Jabatan flex; 12 Medium text-secondary
  - Rows h44, 13 Regular, divider border-subtle; last empty row shows placeholders in text-tertiary (editable inline inputs)
- Add row link (gap6): ikon/userPlus 14 + 13 Medium text-body
- Note: bg-subtle radius 10 pad 10 12, gap10, ikon/link 15 + 12 text-body
- Actions: Kembali | Lewati dulu | Primer `Selesai & kirim undangan` + trailing ikon/check

Strings (ID → EN)
- `LANGKAH 6 DARI 6 · OPSIONAL` → `STEP 6 OF 6 · OPTIONAL`
- `Undang karyawan pertama` → `Invite your first employees`
- `Masukkan nomor HP. Undangan bisa dikirim lewat WhatsApp atau disalin.` → `Enter phone numbers. Invites can be sent via WhatsApp or copied.`
- Headers `Nama` / `Nomor HP` / `Jabatan` → `Name` / `Phone number` / `Position`
- Rows (sample): `Rina Wulandari · 0813-2222-4455 · Kasir` → `Cashier`; `Fajar Nugroho · 0857-3333-1212 · Gudang` → `Warehouse`
- Placeholders: `Nama` / `08xx` / `Jabatan` → `Name` / `08xx` / `Position`
- `Tambah baris` → `Add row`
- `Tiap karyawan dapat tautan undangan (berlaku 7 hari) untuk membuat kata sandi. Gaji dan data lengkap bisa diisi nanti.` → `Each employee gets an invite link (valid for 7 days) to create a password. Salary and full details can be added later.`
- `Selesai & kirim undangan` → `Finish & send invites`

---

## 01.8 Setup selesai — `81:9623` (EN `84:1717`) — 1280x832

Layout
- Page bg-subtle, Latar titik, centered
  - Card w540, pad 36 36 28 36, column gap22, center, radius 16 (radius-dialog), bg-surface, 1px border-default, shadow
    - Check badge 56 circle bg action-primary-bg, ikon/check 26 inverse, shadow
    - Title block (gap6, centered): 22 Medium; 14 text-secondary
    - Summary list (full width, radius 10, 1px border-default); rows h40, pad 0 14, gap10, divider border-subtle
      - Row: status dot 18 (done = filled action-primary-bg + ikon/check 11; skipped = bg-surface + 1px border-default empty) + label w100 13 Medium + value 13 text-secondary + optional chip
      - Chip `Atur nanti`: bg-muted, radius 6, pad 2 8, 12 Medium text-body
    - Actions row gap10, two equal buttons h40: Sekunder (ikon/smartphone + `Pasang di HP`) | Primer (`Ke Beranda` + ikon/arrowRight)

Strings (ID → EN)
- `Toko Maju Jaya siap dipakai` → `Toko Maju Jaya is ready`
- `5 dari 6 langkah selesai. Yang dilewati muncul sebagai tugas di Beranda.` → `5 of 6 steps done. Skipped steps appear as tasks on Home.` (counts dynamic)
- `Usaha` / `Toko Maju Jaya · WIB` → `Business` / `Toko Maju Jaya · WIB`
- `Akun Admin` / `Hendra Wijaya` → `Admin account` / sample
- `Lokasi` / `Toko Pusat · 100 m` → `Location` / `Main Store · 100 m`
- `Jam kerja` / `Sen–Sab, 08.00–17.00` → `Work hours` / `Mon–Sat, 08:00–17:00`
- `Cuti` / `Dilewati · bawaan 12 hari` → `Leave` / `Skipped · default 12 days`
- `Atur nanti` → `Set up later`
- `Karyawan` / `2 undangan terkirim` → `Employees` / `2 invites sent`
- `Pasang di HP` → `Install on phone`
- `Ke Beranda` → `Go to Home`

States: each row done vs skipped (skipped shows empty circle + `Atur nanti` chip linking to that step).
