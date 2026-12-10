# 02 Beranda (Home, admin laptop) — Figma section `53:2257` (EN `84:1770`)

Notation: tokens without `--` (e.g. `text-secondary` = `var(--text-secondary)`). Sizes in px. Default text Inter 14/20 Regular `text-primary`. "Mono" = Space Mono Regular.
Card = radius 10 (radius-lg), 1px border-default, bg-surface. Card header = h48, pad 0 16, gap8, bottom 1px border-subtle, ikon 16 + title 15 Medium.
Count pill "Jumlah" = pad 2 6, radius 5, bg-muted, 1px border-subtle, 11 Medium text-body.
Icon buttons (approve/reject in lists) = h28, pad 0 7, radius 8, shadow-xs; reject = Sekunder (bg-surface, 1px border-default, ikon/x 15); approve = Primer (action-primary-bg, ikon/check 15 inverse).

---

## Shared admin shell (02.1–02.4, and all admin laptop screens) — 1280x832

- Root row, bg-surface
  - Sidebar (component `34:896`) w220, full height, column gap2, pad 14 12 12 12, bg `sidebar-bg`, right 1px border-default
    - Business row h36, pad 0 4, gap9: logo 26 radius 6 bg accent-brand (`TM` 11 Medium inverse) + name 15 Medium
    - 8px spacer; Search box h32, pad 0 6 0 10, gap8, radius 8, bg-surface, 1px border-default: ikon/search 14 + placeholder text-secondary + shortcut chip (bg-muted, radius 4, pad 1 5, `⌘K` 10 Medium text-secondary)
    - 10px spacer; 7 menu items h32, pad 0 8, gap9, radius 6, ikon 16 + label 14
      - Active: bg `sidebar-active`, label Medium, 2px left marker (icon-primary) at x=-12 (flush to sidebar edge)
      - `Pengajuan` has count chip (bg-muted, radius 4, pad 1 6, 11 Medium text-body)
    - Spacer flex
    - Setup card (only while setup incomplete): radius 10, 1px border-default, bg-surface, pad12, gap8
      - Row: 22 circle bg-inverse with ikon/building 12 + `Setup usaha` 13 Medium + `4/6` Mono 12 text-secondary
      - Progress h4 radius 2 bg-muted, fill `chart-line` (4/6)
      - Row: next step 12 text-secondary + `Lanjut` 12 Medium + ikon/chevronRight 12
    - Account row h45, pad 10 6 0 6, gap9, top 1px border-default: avatar 28 circle bg-active (`HW` 10 Medium text-body) + name 13 Medium / role-view 12 text-secondary + ikon/updown 14 (opens 02.4 menu)
  - Main column (flex)
    - Header h50, pad 0 20, bottom 1px border-default: page title 18 Medium; spacer; bell button 32x32 radius 8 (ikon/bell 18, unread dot 7 circle `status-red-text` at 19,6)
    - Toolbar h56, pad 0 20, gap8, bottom 1px border-default: date 14 text-body; spacer; location filter chip h28, pad 0 9 0 8, radius 7, bg-muted, 1px border-subtle: ikon/mapPin 14 + `Lokasi:` text-body + value Medium (dropdown)
    - Content pad 20, column gap16

Shell strings (ID → EN)
- `Toko Maju Jaya` / `TM` (sample)
- `Cari karyawan` → `Search employees`; `⌘K` (Ctrl+K on non-Mac)
- Menu: `Beranda` → `Home`; `Karyawan` → `Employees`; `Kehadiran` → `Attendance`; `Pengajuan` → `Requests`; `Gaji` → `Payroll`; `Pengumuman` → `Announcements`; `Pengaturan` → `Settings`
- `Setup usaha` → `Business setup`; `4/6` (dynamic); `Jam kerja & jatah cuti` → `Work hours & leave` (dynamic: remaining steps); `Lanjut` → `Continue`
- `Hendra Wijaya` / `HW` (sample); `Kelola usaha` → `Manage business`
- `Rabu, 10 Desember 2026` → `Wednesday, 10 December 2026` (sample date, business TZ)
- `Lokasi:` → `Location:`; `Semua` → `All`

---

## 02.1 Beranda — `53:1106` (EN `84:1771`) — 1280x832

Layout (content)
- Stats row: 4 equal cards, gap16, each h134, pad16, column gap14 (no bg fill, 1px border-default, radius 10)
  - Title row: label 15 Regular + spacer + ikon 16 (circleCheck / clock / circleDash / flag)
  - Value 28 Medium
  - Caption row gap6: status dot 7x7 radius 2 + 13 text-secondary. Dot colors: green-text / yellow-text / red-text / icon-secondary
- Row gap16: left column (flex, gap16) + right card w420
  - Card "Perlu tindakan" (header ikon/inbox + title + count pill)
    - Task rows h54, pad 0 16, gap12, divider border-subtle: icon tile 30 radius 8 bg-muted (ikon 15) + text (title 14, sub 12 text-secondary) + count pill + ikon/chevronRight 15; whole row clickable
  - Card "Pengajuan menunggu" (header ikon/inbox + title + count pill + spacer + link `Kotak masuk` 13 Medium + ikon/chevronRight 14)
    - Items h64, pad 11 16, gap10: avatar 28 circle (bg tint-purple/tint-blue/tint-green, initials 10 Medium text-body) + text (title 14, detail 13 text-body, gap3) + right (age 12 text-secondary, reject btn, approve btn; gap10)
    - Footer h66 bg-subtle, centered 13 text-secondary
  - Right card "Kehadiran 7 hari" (header ikon/bars + title + spacer + range 13 text-secondary)
    - Summary pad 16 20 0 20, gap10, baseline: `91%` 28 Medium + ikon/arrowUp 13 + 13 text-secondary
    - Bar chart pad 16 20 12 20: 7 columns gap14, each bar full column width, label above Mono 10 text-secondary; bars `accent-purple-soft`, today's bar `chart-line` with label text-primary; bar height ∝ %; day labels 12 text-secondary centered
    - "Per lokasi" block pad 14 20 16 20, gap12, top 1px border-subtle: caption 13 text-secondary; per location: row (16 tile radius 4 bg accent-brand / accent-green with ikon/building 10 + name 14 + count Mono 12 text-body right) + progress h6 radius 3 bg-muted fill chart-line

Strings (ID → EN) — all numbers/names sample
- `Beranda` → `Home`
- `Sudah masuk` → `Clocked in`; `38 / 46`; `per 08.23` → `as of 08:23`
- `Terlambat` → `Late`; `3`; `lewat toleransi 10 menit` → `past 10-min grace period`
- `Belum hadir` → `Not in yet`; `3`; `shift pagi 08.00` → `morning shift 08:00`
- `Perlu perhatian` → `Needs attention`; `4`; `di luar lokasi · tanpa lokasi` → `off-site · no location`
- `Perlu tindakan` → `Action needed`
- `Absen bertanda` → `Flagged clock-ins`; `Fajar di luar lokasi · Bayu tanpa lokasi · 2 lainnya` → `Fajar off-site · Bayu no location · 2 more`
- `Kontrak segera berakhir` → `Contract ending soon`; `Fajar Nugroho · PKWT berakhir 3 Jan 2027 (24 hari lagi)` → `Fajar Nugroho · fixed-term contract ends 3 Jan 2027 (in 24 days)`
- `Lanjutkan setup` → `Continue setup`; `Jam kerja dan jatah cuti belum diatur` → `Work hours and leave allowance not set yet`; pill `2/6` (sic, sidebar says 4/6)
- `Pengajuan menunggu` → `Pending requests`; `Kotak masuk` → `Inbox`
- `Cuti tahunan · 22–24 Des` → `Annual leave · 22–24 Dec`; `Liburan keluarga. Sisa cuti 9 → 6 hari.` → `Family holiday. Leave balance 9 → 6 days.`; `16 mnt` → `16 min`
- `Reimbursement transportasi · Rp120.000` → `Transport reimbursement · Rp120,000`; `Parkir & tol antar barang ke Bekasi. 1 foto nota.` → `Parking & tolls for a delivery to Bekasi. 1 receipt photo.`; `1 jam` → `1 hr`
- `Sakit · 10–11 Des` → `Sick · 10–11 Dec`; `Surat dokter dari Klinik Sehat terlampir.` → `Doctor's note from Klinik Sehat attached.`; `3 jam` → `3 hrs`
- `+2 pengajuan lain: lembur Budi Santoso, cuti Siti Aminah` → `+2 more requests: Budi Santoso overtime, Siti Aminah leave`
- `Kehadiran 7 hari` → `Attendance, last 7 days`; `Kam – Rab` → `Thu – Wed`
- `91%`; `tepat waktu · naik 2%` → `on time · up 2%`
- Bars `88% 92% 90% 95% 86% 93% 83%`; days `Kam Jum Sab Min Sen Sel Rab` → `Thu Fri Sat Sun Mon Tue Wed`
- `Sudah masuk per lokasi` → `Clocked in by location`; `Toko Pusat 26/28` → `Main Store`; `Cabang Timur 12/18` → `East Branch`

Notes: money format ID `Rp120.000`, EN `Rp120,000`. Avatars: initials of name; tint color per person. Relative times: `mnt/jam` → `min/hr(s)`.

---

## 02.2 Beranda · usaha baru (empty state) — `53:1482` (EN `84:1982`)

Layout (same shell; toolbar has no location chip — single location)
- Stats row same 4 cards; no status dots; captions only
- Row gap16:
  - Left card (flex, full height 536) "Selesaikan setup": header ikon/settings + title + spacer + `4 dari 6 selesai` 13 text-secondary
    - Progress pad 14 16 6 16: track h6 radius 3 bg-muted, fill chart-line
    - 6 step rows h56, pad 0 16, gap12, divider border-subtle
      - Done: ikon/circleCheck 18; title 14 text-secondary; sub 12 text-secondary
      - Pending: ikon/circleDash 18; title 14 Medium text-primary; sub 12 text-secondary; Tombol Sekunder h30 pad 0 11 `Atur sekarang`
  - Right column w420, gap16: two empty-state cards (h260 each), pad 28 24, column gap10, centered
    - Icon tile 44 radius 12 bg-muted with ikon 22 (clock / inbox); title 14 Medium; desc 13 text-secondary centered
    - First card has Tombol Sekunder sm (h32, pad 0 11 0 9) ikon/copy 15 + label

Strings (ID → EN)
- `Sudah masuk` `0 / 2` + `belum ada yang absen` → `no one clocked in yet`
- `Terlambat` `0` + `–`
- `Belum hadir` `–` + `tampil setelah jam masuk` → `shown after start time`
- `Perlu perhatian` `0` + `–`
- `Selesaikan setup` → `Finish setup`; `4 dari 6 selesai` → `4 of 6 done`
- `Usaha` / `Toko Maju Jaya` → `Business`
- `Akun Admin` / `Hendra Wijaya` → `Admin account`
- `Lokasi` / `Toko Pusat · radius 100 m` → `Location` / `Main Store · 100 m radius`
- `Jam kerja` / `Pakai bawaan Senin–Sabtu 08.00–17.00 sampai diatur` → `Work hours` / `Using default Mon–Sat 08:00–17:00 until set`
- `Jatah cuti` / `Pakai bawaan 12 hari sampai diatur` → `Leave allowance` / `Using default 12 days until set`
- `Atur sekarang` → `Set up now`
- `Karyawan pertama` / `2 karyawan · 2 undangan belum dibuka` → `First employees` / `2 employees · 2 invites not opened`
- `Belum ada yang absen hari ini` → `No one has clocked in today`
- `Absen muncul di sini setelah karyawan membuka tautan undangan dan menekan Absen masuk.` → `Clock-ins appear here once employees open their invite link and tap Clock in.`
- `Salin tautan undangan` → `Copy invite link`
- `Belum ada pengajuan` → `No requests yet`
- `Cuti, izin, lembur, dan reimbursement dari karyawan akan masuk ke kotak masuk.` → `Leave, time off, overtime and reimbursement requests from employees will land in the inbox.`

States: sidebar `Pengajuan` has no count chip when 0.

---

## 02.3 Beranda · notifikasi — `53:1729` (EN `84:2087`)

Layout: 02.1 underneath (no scrim) + popover anchored under bell
- Panel w380, absolute at x884 y46 (right-aligned to bell, 4px below header), radius 12, bg-surface, 1px border-default, shadow
  - Header h48, pad 0 16, bottom border-subtle: `Notifikasi` 15 Medium; spacer; `Tandai semua dibaca` 13 Medium text-secondary (text button)
  - Items: pad 12 16, gap10, divider border-subtle
    - Icon tile 28 radius 8 bg-surface 1px border-default with ikon 14 (inbox / inbox / flag / file / circleCheck)
    - Text (gap2): title 13; sub 12 text-secondary
    - Right column (gap6, right-aligned): time 12 text-secondary + unread dot 7 circle `chart-line`
    - Unread: row bg-subtle, title Medium, dot shown. Read: no bg, title Regular, no dot
  - Footer h40, top border-subtle, centered `Lihat semua notifikasi` 13 Medium

Strings (ID → EN)
- `Notifikasi` → `Notifications`; `Tandai semua dibaca` → `Mark all as read`
- `Pengajuan baru dari Rina Wulandari` / `Cuti tahunan 22–24 Des` / `16 mnt` → `New request from Rina Wulandari` / `Annual leave 22–24 Dec` / `16 min` (unread)
- `Pengajuan baru dari Fajar Nugroho` / `Reimbursement Rp120.000` / `1 jam` → `New request from Fajar Nugroho` / `Reimbursement Rp120,000` / `1 hr` (unread)
- `Absen di luar lokasi` / `Fajar Nugroho · 340 m dari Cabang Timur` / `08.21` → `Off-site clock-in` / `Fajar Nugroho · 340 m from East Branch` / `08:21` (unread)
- `Kontrak Fajar Nugroho berakhir 24 hari lagi` / `PKWT sampai 3 Jan 2027` / `Kemarin` → `Fajar Nugroho's contract ends in 24 days` / `Fixed-term until 3 Jan 2027` / `Yesterday` (read)
- `Rina Wulandari membuka undangan` / `Akun aktif, siap absen` / `8 Des` → `Rina Wulandari opened her invite` / `Account active, ready to clock in` / `8 Dec` (read)
- `Lihat semua notifikasi` → `See all notifications`

Time format: today → relative (`16 mnt`, `1 jam`) or clock `HH.MM`; yesterday → `Kemarin`; older → `D Mon`.

---

## 02.4 Beranda · menu akun (language switch) — `53:2002` (EN `84:2348`)

Layout: 02.1 underneath (no scrim) + menu opening upward from sidebar account row
- Menu w240, absolute at x12 y462 (bottom just above account row), column gap2, pad6, radius 10, bg-surface, 1px border-default, shadow
  - Info pad 8 10, gap2: name 13 Medium; `phone · role` 12 text-secondary
  - Divider 1px border-subtle
  - Section label pad 6 10 2 10: 12 text-secondary
  - View options (radio-like), h46, pad 7 10, gap10, radius 6: ikon 15 + text (title 13, sub 11 text-secondary) + ikon/check 14 on selected. Selected: bg `sidebar-active`, title Medium
    - ikon/building `Kelola usaha` (selected) | ikon/user `Akun saya`
  - Divider
  - Language row h42, pad 8 10, gap10: ikon/globe 15 + `Bahasa` 13 text-body + segmented control (bg-muted, radius 7, pad2, gap2; segments 30x22 radius 5, 12 Medium; active = bg-surface + shadow + text-primary; inactive = text-secondary)
  - `Ubah kata sandi` row h34 (ikon/key 15, 13 text-body)
  - `Keluar` row h34 (ikon/logout 15, 13 text-body)

Strings (ID → EN)
- `Hendra Wijaya` (sample); `0812-1111-2233 · Admin` (sample phone; role `Admin`)
- `Tampilan` → `View`
- `Kelola usaha` → `Manage business`; `Menu Admin` → `Admin menu`
- `Akun saya` → `My account`; `Absen, cuti, slip milik sendiri` → `Your own records`
- `Bahasa` → `Language`; `ID` / `EN`
- `Ubah kata sandi` → `Change password`
- `Keluar` → `Sign out`

States: language segmented control persists choice (ID default). `Akun saya` switches to the employee view (only if admin "also clocks in", see 01.3). Menu items hover = bg sidebar-active.
