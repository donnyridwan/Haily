# 04 Kehadiran (Attendance, admin laptop) 04.1–04.7 + 09.11–09.13 (employee phone attendance) — Figma section `56:5085` (EN `84:4612`)

Notation: tokens without `--` (e.g. `text-secondary` = `var(--text-secondary)`). Sizes in px. Default text Inter 14/20 Regular `text-primary`. "Mono" = Space Mono Regular.
Admin shell (Sidebar + header h50) per `02-home.md`; active menu `Kehadiran`; header title `Kehadiran` 18 Medium + spacer + bell.
Shared pieces (Segment button, Segmented control, Filter chip, Search box, Tombol variants, Lencana, Avatar 24, Count pill, Form field "Isian", Catatan, Dialog + scrim) are defined at the top of `03-employees.md`.
Times: ID uses `07.48`, EN uses `07:48` (format via locale). Times always server time in business TZ.

## Shared: Attendance toolbar (04.1–04.7)
- h56, pad 0 20, gap8, bottom border-default
- Left: 3 Segment buttons (view switch): `Harian` (ikon/clock) | `Bulanan` (ikon/calendar) | `Jadwal shift` (ikon/layers); active = border icon-primary
- Spacer, then per view:
  - Harian: date nav (gap4): Tombol Sekunder icon-only 31x32 ikon/chevronLeft + Tombol Sekunder `Rab, 10 Des 2026` (ikon/calendar, opens date picker) + icon-only ikon/chevronRight; then chip `Lokasi:` + value Medium (`Semua`)
  - Bulanan: same nav with `Desember 2026`; Tombol Sekunder `Unduh spreadsheet` (ikon/download)
  - Jadwal shift: nav with `7 – 13 Des 2026`; Tombol Sekunder `Salin dari minggu lalu` (ikon/repeat); Tombol Sekunder `Kelola shift` (ikon/settings) → 04.7

Toolbar strings (ID → EN): `Kehadiran` → `Attendance`; `Harian` → `Daily`; `Bulanan` → `Monthly`; `Jadwal shift` → `Shift schedule`; `Lokasi:` → `Location:`; `Semua` → `All`; `Unduh spreadsheet` → `Download spreadsheet`; `Salin dari minggu lalu` → `Copy from last week`; `Kelola shift` → `Manage shifts`; dates sample (`Rab, 10 Des 2026` → `Wed, 10 Dec 2026`, `Desember 2026` → `December 2026`, `7 – 13 Des 2026` → `7 – 13 Dec 2026`)

---

## 04.1 Kehadiran · rekap harian — `56:3769` (EN `84:4613`) — 1280x832

Layout (below shared toolbar, Harian active)
- Counter band "Penghitung" h99, pad 16 20, gap12, bottom border-default: 5 equal tiles, each pad 10 12, column gap6, radius 8, 1px border-default (no fill)
  - Label row gap6: dot 7x7 radius 2 + 13 text-secondary
  - Value row gap5, baseline: 20 Medium + optional suffix 12 text-secondary
  - Tiles/dots: Sudah masuk (green-text, `38` + `/ 46`) · Terlambat (yellow-text) · Belum hadir (red-text) · Belum absen pulang (blue-text, suffix `kemarin`) · Perlu perhatian (icon-secondary, suffix `bertanda`). Tiles are clickable filters (implied).
- Filter bar h52, pad 0 20, gap8, bottom border-default: chips `Status` (ikon/circleDash), `Shift` (ikon/layers), `Dikoreksi` (ikon/edit); spacer; sort hint 13 text-secondary
- Group header h40 (bg-muted, as 03.1): ikon/chevronDown + ikon/flag 15 `Perlu perhatian` + count `7`; second group ikon/circleCheck `Sudah masuk` `38`
- Table header h38, gap16, pad 0 20; rows h48, bottom border-subtle. Columns: Nama flex (avatar + name) | Shift w90 (14 text-body) | Masuk w60 (Mono 13 text-primary, or `–` 14 text-tertiary) | Pulang w60 (same) | Lokasi absen w200 (ikon 14 + 14 text-body) | Status w150 (Lencana) | actions w16 (ikon/more → row menu; implied entries: detail 04.2, koreksi 04.3, tandai alfa 04.4 — menu not drawn)
  - Location icon: normal ikon/mapPin icon-secondary; off-site ikon/mapPin `status-yellow-text`; no GPS ikon/mapPinOff `status-red-text`
  - Status Lencana: Belum hadir=Merah, Terlambat=Kuning, Belum absen pulang=Biru, Hadir=Hijau, `Hadir · dikoreksi`=Hijau
- "Perlu perhatian" sorted first (not present, late, off-site, no location, missing clock-out). The "Sudah masuk" table has no header row.
- Phone: rows → cards (see 10-mobile-admin.md 10.5).

Strings (ID → EN)
- Counters: `Sudah masuk` → `Clocked in`; `/ 46` (total); `Terlambat` → `Late`; `Belum hadir` → `Not in yet`; `Belum absen pulang` → `Not clocked out`; `kemarin` → `yesterday`; `Perlu perhatian` → `Needs attention`; `bertanda` → `flagged`
- Chips: `Status` → `Status`; `Shift` → `Shift`; `Dikoreksi` → `Corrected`; `Urut: perlu perhatian di atas` → `Sort: needs attention first`
- Columns: `Nama` → `Name`; `Shift`; `Masuk` → `In` (EN Figma says `Sign in` — mistranslation, use `In`/`Clock in`); `Pulang` → `Out`; `Lokasi absen` → `Clock-in location`; `Status`
- Cells: `Pagi` → `Morning`; `Pagi (9 Des)` → `Morning (9 Dec)` (previous-day shift); `Belum absen` → `Not clocked in`; `Di luar lokasi · 340 m` → `Off-site · 340 m`; `Tanpa lokasi` → `No location`; `Toko Pusat · 8 m` → `Main Store · 8 m` (distance dynamic)
- Lencana: `Belum hadir` → `Not in yet`; `Terlambat` → `Late`; `Belum absen pulang` → `Not clocked out`; `Hadir` → `Present`; `Hadir · dikoreksi` → `Present · corrected`
- `Perlu perhatian` → `Needs attention`; `Sudah masuk` → `Clocked in`
- Sample: counts 38/46/3/3/1/3/7, names, times 07.48–08.21

---

## 04.2 Kehadiran · detail absen — `56:4209` (EN `84:4862`) — 1280x832

Layout: shared toolbar (Harian, date nav; no location chip). Content is master–detail:
- Left list "Daftar" w400, right border-default: group header `Perlu perhatian 7`; table header (Nama flex | Masuk w50 | Status w120); rows h56: avatar + column (name 14, sub 12 text-secondary = location/state) | Mono 13 time | Lencana. Selected row bg-muted.
  - Extra Lencana here: `Belum pulang` (Biru); sub `Belum absen pulang kemarin`
- Right "Rincian" flex:
  - Header h64, pad 0 24, gap10, bottom border-default: avatar 32 (initials 12 Medium) + column (`Nama · Jabatan` 14 Medium; `Lokasi · shift pagi 08.00–17.00` 13 text-secondary) + Tombol Sekunder `Profil` (ikon/user) + Tombol Primer `Koreksi absen` (ikon/edit) → 04.3
  - Body pad 20 24, column gap16:
    - Status row gap8: Lencana `Terlambat 21 menit` (Kuning) + Lencana `Di luar lokasi` (Kuning); spacer; `Absen pulang: belum` 13 text-secondary
    - Evidence row h250, gap12: selfie w210 radius 10 (image cover) with caption chip bottom-left (pad 4 8, radius 6, bg-surface, 12 Medium `Selfie · 08.21`); map flex radius 10, 1px border-default, bg-subtle (static map illustration "Peta": geofence circle fill `chart-fill` + dashed stroke `chart-line`, location pin `chart-line`, clock-in pin `status-red-text`), overlay label top-left (pad 4 8, radius 6, bg-surface, border-default, shadow-xs, red dot + 12 text)
    - Definition rows (label w150 14 text-secondary, value 14): Jam masuk, Lokasi absen, Akurasi GPS, Catatan karyawan (quoted)
- Map in Figma is a drawn illustration. Suggestion: render a simple SVG (geofence circle + points), no third-party map tiles (no external dependency rule).

Strings (ID → EN)
- `Perlu perhatian` → `Needs attention`; `Nama` → `Name`; `Masuk` → `In` (Figma EN: `Sign in`, fix); `Status`
- Row subs: `Di luar lokasi · 340 m` → `Off-site · 340 m`; `Tanpa lokasi` → `No location`; `Belum absen` → `Not clocked in`; `Belum absen pulang kemarin` → `Didn't clock out yesterday`
- Lencana: `Terlambat` → `Late`; `Hadir` → `Present`; `Belum hadir` → `Not in yet`; `Belum pulang` → `Not out yet`
- `Profil` → `Profile`; `Koreksi absen` → `Correct attendance`
- `Terlambat 21 menit` → `21 min late`; `Di luar lokasi` → `Off-site`; `Absen pulang: belum` → `Clock-out: not yet`
- `Selfie · 08.21` → `Selfie · 08:21`; `340 m dari Cabang Timur` → `340 m from East Branch`
- `Jam masuk` → `Start time` (Figma EN; `Clock-in time` reads better); `08.21 (jam server) · toleransi sampai 08.10` → `08:21 (server time) · grace period until 08:10`
- `Lokasi absen` → `Clock-in location`; `Jl. Raya Kalimalang · radius Cabang Timur 100 m` → `Jl. Raya Kalimalang · East Branch radius 100 m`
- `Akurasi GPS` → `GPS accuracy`; `18 m · batas 100 m` → `18 m · limit 100 m`
- `Catatan karyawan` → `Employee note`
- Sample: `Fajar Nugroho · Kurir` → `Fajar Nugroho · Courier`; `Cabang Timur · shift pagi 08.00–17.00` → `East Branch · morning shift 08:00–17:00`; `“Mampir ambil barang di agen dulu.”` → `“Stopped by the supplier to pick up stock first.”`

---

## 04.3 Kehadiran · koreksi absen — `56:4510` (EN `84:5017`) — 1280x832

Layout: 04.1 underneath (Lukman's shift cell reads `Pagi · kemarin`) + scrim + Dialog w480 (Figma 400,200), h~432.
- Header: title (name dynamic) + subtitle (date · shift) + ikon/x
- Body gap14:
  - Recorded box "Tercatat" pad 10 12, gap16, radius 8, bg-subtle, 1px border-subtle: 2 equal columns (label 12 text-secondary, value 14 Medium, gap2)
  - Row gap12: Isian `Jam masuk` (time, ikon/clock) + Isian `Jam pulang` (time, ikon/clock; drawn focused = border icon-primary)
  - Isian `Alasan koreksi` textarea h88 (required) + helper 12 text-secondary
- Actions: Tombol Sekunder `Batal` + Tombol Primer `Simpan koreksi` (ikon/check)
- Save writes activity log and marks row "dikoreksi" (→ Lencana `Hadir · dikoreksi`, filter chip `Dikoreksi`).

Strings (ID → EN)
- `Koreksi absen Lukman Hakim` → `Correct attendance for Lukman Hakim`
- `Selasa, 9 Des 2026 · shift pagi 08.00–17.00` → `Tuesday, 9 Dec 2026 · morning shift 08:00–17:00`
- `Tercatat masuk` → `Recorded in`; `Tercatat pulang` → `Recorded out`; `belum ada` → `none`
- `Jam masuk` → `Start time`; `Jam pulang` → `End time`
- `Alasan koreksi` → `Reason for correction`
- `Wajib diisi. Tercatat di log aktivitas dan baris ditandai “dikoreksi”.` → `Required. Recorded in the activity log and the row is marked “corrected”.`
- `Batal` → `Cancel`; `Simpan koreksi` → `Save correction`
- `Pagi · kemarin` → `Morning · yesterday`
- Sample: `07.55`, `17.10`, `Lupa absen pulang. Sudah konfirmasi lewat WhatsApp, pulang 17.10.` → `Forgot to clock out. Confirmed via WhatsApp, left at 17:10.`
- Error state (empty reason) not drawn: use field error style (border + 12 helper `status-red-text`).

---

## 04.4 Kehadiran · tandai alfa — `56:4806` (EN `84:5306`) — 1280x832

Layout: 04.1 underneath + scrim + Dialog w440 (Figma 420,275), h~282.
- Header: title (question, name dynamic) + subtitle + ikon/x
- Body gap14: Catatan (ikon/info); Isian `Catatan (opsional)` text
- Actions: Tombol Sekunder `Batal` + Tombol Bahaya `Tandai alfa` (ikon/flag)

Strings (ID → EN)
- `Tandai Agus Pratama alfa?` → `Mark Agus Pratama as unexcused?`
- `Rabu, 10 Des 2026 · belum absen dan tidak ada pengajuan.` → `Wednesday, 10 Dec 2026 · not clocked in and no request.`
- `Alfa dihitung terpisah dari Tidak hadir dan tampil di rekap bulanan serta catatan pendamping gaji.` → `Unexcused is counted separately from Absent and shows in the monthly summary and payroll notes.`
- `Catatan` → `Note`; `(opsional)` → `(optional)`
- `Batal` → `Cancel`; `Tandai alfa` → `Mark unexcused`
- Sample: `Tidak bisa dihubungi sampai 10.00` → `Unreachable until 10:00`

---

## 04.5 Kehadiran · rekap bulanan — `57:4502` (EN `84:5578`) — 1280x832

Layout (toolbar: Bulanan active, month nav, `Unduh spreadsheet`)
- Filter bar h52, pad 0 20, gap8, bottom border-default: Search w220 h30 (`Cari nama`, no fill) + chip `Lokasi: Semua`; spacer; period note 13 text-secondary
- Table: header h38, gap16, pad 0 20, border-subtle; rows h48. Columns: Nama flex (avatar + name) | 8 numeric columns w70 (last `Lembur` w64), header + values centered
  - Values Mono 13; non-zero text-primary, zero text-tertiary; Lembur shown as `4 j`
- Totals row "Total" h44, pad 0 20, gap16, bg-subtle, bottom border-default: label 14 text-secondary + Mono 13 text-primary totals
- Download = .xlsx/.csv of the same table (format not specified in Figma).

Strings (ID → EN)
- `Cari nama` → `Search name`; `Lokasi:` → `Location:`; `Semua` → `All`
- `1–10 Des · 8 hari kerja berjalan` → `1–10 Dec · 8 work days so far` (dynamic)
- Columns: `Nama` → `Name`; `Hadir` → `Present`; `Terlambat` → `Late`; `Tidak hadir` → `Absent`; `Alfa` → `Unexcused`; `Cuti` → `Leave`; `Izin` → `Excused` (glossary says `Personal leave / Time off`; Figma EN uses `Excused` — confirm); `Sakit` → `Sick`; `Lembur` → `Overtime`
- `4 j` → `4 h` (hours suffix)
- `Total 46 karyawan` → `Total 46 employees`
- Sample: 10 rows (adds Maya Putri / MP), totals 318/17/3/2/4/3/5/41 j

---

## 04.6 Kehadiran · jadwal shift — `57:4911` (EN `84:5869`) — 1280x832

Layout (toolbar: Jadwal shift active, week nav, `Salin dari minggu lalu`, `Kelola shift`)
- Legend bar h52, pad 0 20, gap8, bottom border-default: chip `Lokasi: Toko Pusat` (schedule is per location); spacer; legend items gap6 each: swatch 10x10 radius 3 + 1px border-default + 13 text-body
  - Swatches: Pagi `tint-purple`, Siang `tint-blue`, Malam `status-yellow-bg`, Libur `bg-muted`
- Grid "Tabel jadwal": header h40, pad 0 20, gap8, bottom border-subtle: `Karyawan` col w190 (14 text-secondary) + 7 equal day cols (h26, radius 6, centered 13 text-secondary; today = bg-muted, 13 Medium text-primary)
  - Rows h58, pad 0 20, gap8, bottom border-subtle: name col w190 (avatar + name) + 7 cells
  - Cell h42, pad 5 8, radius 7, column, vertically centered: shift name 13 Medium text-primary + hours Mono 10 text-body; bg = shift swatch. Libur cell: bg-muted, `Libur` 13 Regular text-secondary, no hours.
  - Click a cell → pick shift (picker not drawn).
- Footer h44, pad 0 20, gap8: ikon/circleCheck 14 `status-green-text` + 13 text-secondary (autosave)
- Shift colour is decoration only; every cell shows the shift name (rule: never colour alone).

Strings (ID → EN)
- `Lokasi:` → `Location:`; `Toko Pusat` → `Main Store` (sample)
- Legend: `Pagi 08–17` → `Morning 08–17`; `Siang 13–22` → `Afternoon 13–22`; `Malam 22–06` → `Night 22–06`; `Libur` → `Off` (shift names/times are user data)
- `Karyawan` → `Employees`
- Days: `Sen 7` → `Mon 7`, `Sel 8` → `Tue 8`, `Rab 9` → `Wed 9`, `Kam 10` → `Thu 10`, `Jum 11` → `Fri 11`, `Sab 12` → `Sat 12`, `Min 13` → `Sun 13`
- Cells: `Pagi`/`Siang`/`Malam` + `08.00–17.00` → `08:00–17:00`
- `Tersimpan otomatis · karyawan melihat jadwal minggu ini dan minggu depan di HP` → `Saved automatically · employees see this week and next week on their phones`
- Sample: 8 employees, assignments

---

## 04.7 Kehadiran · kelola shift — `57:5304` (EN `84:6141`) — 1280x832

Layout: 04.6 + scrim + Dialog w520 (Figma 380,200), h~432.
- Header: `Kelola shift` + subtitle + ikon/x
- Body gap14:
  - Shift list: bordered box radius 10, 1px border-default; rows h52, pad 0 14, gap10, dividers border-subtle: swatch 12x12 radius 3 (+ border-default) + name 14 Medium + hours Mono 12 text-body + optional Lencana (Abu `Lewat tengah malam` for overnight) + spacer + Hantu ikon/edit + Hantu ikon/trash
  - `Tambah shift` 13 Medium
  - Add row gap10, bottom-aligned: Isian `Nama` (flex, placeholder text-tertiary) + Isian `Masuk` w100 (time, ikon/clock) + Isian `Pulang` w100 + Tombol Sekunder h38 `Tambah` (ikon/plus)
- Actions: Tombol Primer `Selesai`
- Overnight detection: end < start → show `Lewat tengah malam` badge (business rule: overnight shifts).
- Delete/edit confirmations not drawn.

Strings (ID → EN)
- `Kelola shift` → `Manage shifts`
- `Shift dipakai di jadwal mingguan. Karyawan tanpa shift mengikuti jam kerja usaha.` → `Shifts are used in the weekly schedule. Employees without a shift follow the business work hours.`
- `Lewat tengah malam` → `Past midnight`
- `Tambah shift` → `Add shift`; `Nama` → `Name`; `Contoh: Pagi Sabtu` → `e.g. Saturday morning` (placeholder); `Masuk` → `In` (Figma EN `Sign in` — fix); `Pulang` → `Out`; `Tambah` → `Add`
- `Selesai` → `Done`
- Sample: `Pagi 08.00 – 17.00`, `Siang 13.00 – 22.00`, `Malam 22.00 – 06.00` (EN Morning/Afternoon/Night, `08:00 – 17:00`), new-shift times `08.00`/`14.00`

---

# Employee phone — Kehadiran (09.11–09.13), section `63:8668` (EN `84:9888`)

Phone notation as in `09a-mobile-employee-basics.md` (status bar mock; Tab Bar Karyawan; sub-page header h52).
Tab header (09.11, 09.13): h52, pad 0 16, bottom border-default: title 20 Medium (flex) + bell 32 (ikon/bell 20, red dot 7 at 19,5).

## 09.11 Kehadiran · riwayat — `64:8530` (EN `84:10273`) — 390x844

Layout
- Tab header `Kehadiran`
- Content pad16, column gap12 (scrolls):
  - Segmented control full width: `Riwayat` (active) | `Jadwal shift`
  - Month nav h30, gap8: Tombol Sekunder icon-only 31x30 chevronLeft + label centered 14 Medium + chevronRight
  - Summary strip h60, radius 10, 1px border-default: 4 equal cells pad10, gap2, right dividers border-default; value 18 Medium + label 12 text-secondary
  - Day list card (radius 10, border-default): rows h54, pad 0 14, gap10, dividers border-subtle: column gap2 (date 14 Medium; times Mono 11 text-secondary `in – out`, `–` when missing; or 12 text-secondary `Tidak ada jadwal`) + Lencana + ikon/chevronRight 14 icon-secondary → 09.12
  - Lencana: Hadir=Hijau, Terlambat=Kuning, Libur=Abu (others e.g. Alfa=Merah, Cuti=Biru implied by palette, not drawn)
- Tab Bar Karyawan, active `Kehadiran`

Strings (ID → EN)
- `Kehadiran` → `Attendance`; `Riwayat` → `History`; `Jadwal shift` → `Shift schedule`
- `Desember 2026` → `December 2026` (sample)
- Summary: `Hadir` → `Present`; `Terlambat` → `Late`; `Cuti/izin` → `Leave`; `Alfa` → `Unexcused`
- Rows: `Rab, 10 Des` → `Wed, 10 Dec` (sample); `07.48 – –` → `07:48 – –`; `Tidak ada jadwal` → `Not scheduled`
- Lencana: `Hadir` → `Present`; `Terlambat` → `Late`; `Libur` → `Off`
- Tabs: `Beranda` → `Home`, `Kehadiran` → `Attendance`, `Pengajuan` → `Requests`, `Slip` → `Payslips`, `Profil` → `Profile`
- Sample: 7/1/0/0, dates 5–10 Dec, times

## 09.12 Kehadiran · detail hari — `64:8659` (EN `84:10350`) — 390x844

Layout (no tab bar)
- Sub-page header: ikon/arrowLeft 20 + date title 17 Medium
- Content pad16, gap12:
  - Status row gap8: Lencana (`Terlambat 14 menit`, Kuning) + spacer + shift 13 text-secondary
  - Punch card ×2 (in, out): pad12, gap12, radius 10, border-default: selfie thumb 72x74 radius 8 (image) + column gap4: label 13 text-secondary; time Mono 22 text-primary; location row gap6 (ikon/mapPin 13 `status-green-text` when inside radius + 13 text-body)
  - Catatan (ikon/info): retention note
- Missing punch / off-site variants not drawn (use ikon/mapPin yellow / mapPinOff red as in 04.1).

Strings (ID → EN)
- `Sen, 8 Des 2026` → `Mon, 8 Dec 2026` (sample)
- `Terlambat 14 menit` → `14 min late` (n dynamic)
- `Shift pagi 08.00–17.00` → `Morning shift 08:00–17:00`
- `Absen masuk` → `Clock in`; `Absen pulang` → `Clock out`
- `Toko Pusat · 18 m` → `Main Store · 18 m` (sample)
- `Foto absen disimpan 90 hari. Kalau ada yang salah, hubungi Admin untuk koreksi.` → `Clock-in photos are kept for 90 days. If something's wrong, ask your Admin to correct it.` (90 = configured retention)
- Sample times `08.14`, `17.02`

## 09.13 Kehadiran · jadwal shift — `64:8700` (EN `84:10380`) — 390x844

Layout
- Tab header `Kehadiran`; content pad16, gap12; Segmented control with `Jadwal shift` active
- Week caption 13 Medium text-secondary, then week card (radius 10, border-default): 7 rows h38, pad 0 14, gap8, dividers border-subtle; 3 equal columns:
  - Day 13 text-body (today: 13 Medium text-primary, row bg-subtle)
  - Shift chip centered: pad 2 8, radius 5, 12 Medium text-primary, bg = shift colour (Pagi tint-purple, Siang tint-blue, Libur bg-muted)
  - Hours right-aligned Mono 11 text-secondary (empty for Libur)
- Second caption + card for next week (only this week + next week are shown)
- Tab Bar Karyawan, active `Kehadiran`

Strings (ID → EN)
- `Riwayat` → `History`; `Jadwal shift` → `Shift schedule`
- `Minggu ini · 7–13 Des` → `This week · 7–13 Dec`; `Minggu depan · 14–20 Des` → `Next week · 14–20 Dec` (dates dynamic)
- Days `Sen 7` … `Min 13` → `Mon 7` … `Sun 13`
- `Pagi` → `Morning`; `Siang` → `Afternoon`; `Libur` → `Off`; `08.00 – 17.00` → `08:00 – 17:00`
