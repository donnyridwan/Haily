# 10 HP Admin / Admin mobile (phone 10.1–10.7)

Source: Figma `JNdFjAreICfOeiLakvgKcE`, page Trackly (ID) with strings from Trackly EN.
Notation: sizes in px; colors are token names from `docs/design/tokens.css`. Default text = Inter 14/20 Regular `--text-primary`.
"T13M" = Inter 13 Medium. Mono = Space Mono Regular.

## Shared phone shell

```
Frame 390x844, bg --bg-surface, column
  Status bar h44, px28 (device chrome; "09.41" sample — not rendered by the app)
  Top header h52, px16, gap10, align center, border-bottom 1 --border-default
    Tab root: title Inter 20 Medium · [count chip] · spacer · right action (32x32)
    Pushed page (10.7): ikon/arrowLeft + title Inter 17 Medium
  Body (fill, scroll) p16, column gap12
  Tab Bar Admin (component) h78, px6, pb24 (safe area), bg --bg-surface, border-top 1 --border-default
    Tabs: Beranda/Home (ikon/home) · Karyawan/Employees (ikon/users) · Pengajuan/Requests (ikon/inbox) · Kehadiran/Attendance (ikon/clock) · Lainnya/More (ikon/more)
    Active: label Medium + 2px top marker (see TabBar.svelte)
```
Shared pieces
- Count chip: px6–7 py2, radius 5, bg --bg-muted, border 1 --border-subtle, T11M --text-body.
- Bell button 32x32: ikon/bell + 7x7 dot --status-red-text at x19,y5.
- List card: radius --radius-lg (10), border 1 --border-default, bg --bg-surface; rows separated by 1px --border-subtle.
- Person row h56, px12, gap10: avatar 30 circle (initials Inter 10 Medium --text-body, bg one of --tint-red/--tint-purple/--tint-blue/--tint-green/--status-yellow-bg, picked per person) · [name 14 / sub 12 --text-secondary, gap2] (fill) · Lencana · optional ikon/chevronRight.
- Lencana (Badge): 7x7 square radius 2 in status color + 13 --text-body label, gap6, no background. Colors: Abu=--icon-secondary, Hijau=--status-green-text, Kuning=--status-yellow-text, Merah=--status-red-text, Biru=--status-blue-text.
- Segmented control: h34 (h40 in 10.6), p3, gap2, radius 9, bg --bg-muted; segment radius 7; active bg --bg-surface + --shadow-xs, 14 Medium --text-primary; inactive 14 Regular --text-secondary. (SegmentedControl.svelte)
- Tombol HP (lg): h44, px16, radius --radius-button-lg (10), full width, 14 Medium.
- Tombol Kecil (sm): h28, px10, radius --radius-sm (6), 13 Medium.

---

## 10.1 Beranda admin / Admin home — `68:9042` (EN `84:11377`), 390, tab Beranda

```
Header: "Beranda" · spacer · bell
Body gap12
  Date row (space-between): date 13 --text-secondary · location chip (px8 py3, gap4, radius 6, bg --bg-muted, ikon/mapPin 12 + T12M "Semua")
  Counter grid 2x2, gap8
    Tile p10/12, gap6, radius --radius-lg, border 1 --border-default
      Label row gap6: 7x7 square radius 2 (status color) + 13 --text-secondary
      Value row gap4 baseline: Inter 22 Medium --text-primary + optional "/ 46" 12 --text-secondary
    Tiles: Sudah masuk (green) 38/46 · Terlambat (yellow) 3 · Belum hadir (red) 3 · Perlu perhatian (--icon-secondary) 3
  Section title "Perlu tindakan" Inter 16 Medium, pt4
  Action list card: rows h58, px12, gap10
    icon tile 30x30 radius --radius-md bg --bg-muted (icon 16) · [title 14 / sub 12 --text-secondary] (fill) · count chip · ikon/chevronRight
Tab Bar Admin (Beranda active)
```
Strings (ID → EN)
- Beranda → Home
- Rabu, 10 Desember 2026 → Wednesday, 10 December 2026 (sample date, long format)
- Semua → All (location filter; only when 2+ locations)
- Sudah masuk → Clocked in · Terlambat → Late · Belum hadir → Not in yet · Perlu perhatian → Needs attention
- Perlu tindakan → Action needed
- Pengajuan menunggu → Pending requests / "Rina, Fajar, Nur, dan 2 lainnya" → "Rina, Fajar, Nur and 2 more" (ikon/inbox, chip 5)
- Absen bertanda → Flagged clock-ins / "Fajar di luar lokasi · Bayu tanpa lokasi" → "Fajar off-site · Bayu no location" (ikon/flag, 3)
- Kontrak segera berakhir → Contract ending soon / "Fajar Nugroho · 24 hari lagi" → "Fajar Nugroho · in 24 days" (ikon/file, 1)
- Lanjutkan setup → Continue setup / Jam kerja dan jatah cuti → Work hours and leave allowance (ikon/settings, chip "4/6")
- Numbers and names are sample. Rows with count 0 should hide (not drawn).

---

## 10.2 Karyawan / Employees — `68:9176` (EN `84:11459`), 390, tab Karyawan

```
Header: "Karyawan" · count chip "46" · spacer · add button 32x32 radius --radius-md border 1 --border-default (ikon/userPlus)
Body gap12
  Search h38, px10, gap8, radius --radius-md, border 1 --border-default: ikon/search · placeholder 14 --text-tertiary (fill) · ikon/filter
  Segmented: "Aktif 44" (active) | "Nonaktif 2"
  List card: person rows (no chevron), badge = employment/status
Tab Bar Admin (Karyawan active)
```
Strings (ID → EN)
- Karyawan → Employees · Cari nama → Search name
- Aktif {n} → Active {n} · Nonaktif {n} → Inactive {n}
- Badges: Tetap → Permanent (Abu) · Kontrak → Contract (Biru) · SP1 aktif → Warning 1 active (Kuning) · Kontrak habis {n} hr → Contract ends in {n} d (Merah) · Undangan terkirim → Invite sent (Kuning) · Belum diundang → Not invited (Abu)
- Sub line "{jabatan} · {lokasi}": Supervisor → Supervisor · Kasir → Cashier · Staf gudang → Warehouse staff · Kurir → Courier; Toko Pusat → Main Store · Cabang Timur → East Branch
- Sample people (sample): Dewi Lestari DL, Rina Wulandari RW, Budi Santoso BS, Agus Pratama AP, Fajar Nugroho FN, Bayu Firmansyah BF, Nur Aisyah NA

Behavior: tap row → employee profile; add button → add employee (laptop 03.3 flow).

---

## 10.3 Pengajuan / Requests — `68:9308` (EN `84:11530`), 390, tab Pengajuan

```
Header: "Pengajuan" · count chip "5" · spacer · bell
Body gap12
  Segmented: "Menunggu 5" (active) | "Selesai"
  Request list card; item p12, gap10, row:
    avatar 28 circle (initials 10 Medium)
    Text column (fill) gap3
      Top row gap6: name 14 Medium (fill) · age 12 --text-secondary
      Summary 14 --text-primary ("{type} · {dates|amount}")
      Note row gap6: 13 --text-secondary; warning variant: ikon/triangle 14 + 13 --status-yellow-text
      Action row pt6, gap6: Lencana (type) · spacer · Tombol Sekunder sm "Tolak" · Tombol Primer sm "Setujui"
  Footer link centered: "+2 pengajuan lain" T13M --text-secondary
Tab Bar Admin (Pengajuan active)
```
Strings (ID → EN)
- Pengajuan → Requests · Menunggu {n} → Pending {n} · Selesai → Done
- Tolak → Reject · Setujui → Approve
- Type badges: Cuti → Leave (Hijau) · Reimbursement → Reimbursement (Biru) (others per laptop 05.x: Izin, Sakit, Lembur)
- Cuti tahunan · 22–24 Des → Annual leave · 22–24 Dec
- Reimbursement · Rp120.000 → Reimbursement · Rp120,000
- Liburan keluarga. Sisa 9 → 6 hari. → Family holiday. Balance 9 → 6 days. (employee note + balance before → after)
- Parkir & tol ke Bekasi. 1 foto nota. → Parking & tolls to Bekasi. 1 receipt photo.
- Melebihi sisa cuti {n} hari. → Exceeds balance by {n} days. (warning, yellow + ikon/triangle)
- Age: 16 mnt → 16 min · 1 jam → 1 hr · 2 jam → 2 hrs
- +{n} pengajuan lain → +{n} more requests
- Sample people: Rina Wulandari, Fajar Nugroho, Nur Aisyah (sample)

---

## 10.4 Pengajuan · tolak / Requests · reject — `68:9427` (EN `84:11600`), 390

Underlay: 10.3. Scrim --scrim over the full screen (Figma scrim layer is misplaced at y744 and renders nothing; treat as full-screen).
```
Bottom sheet, full width, bottom-anchored (h≈360), pt10 px16 pb28, column gap14,
  radius 16 16 0 0 (--radius-dialog top corners), bg --bg-surface, 2 shadows
  Grab handle: 36x4 radius 2 bg --border-default, centered
  Title Inter 17 Medium
  Body column gap10
    Context 13 --text-secondary
    Field "Alasan penolakan": label T13M · textarea h88 (pt10 pl11 pr10, radius --radius-md, focused border 1 --icon-primary) · hint 12 --text-secondary
    Tombol Primer HP full width "Tolak pengajuan"
    Tombol Sekunder HP full width "Batal"
```
Strings (ID → EN)
- Tolak cuti {name}? → Reject {name}'s leave? (sample Rina Wulandari)
- Cuti tahunan · 22–24 Des 2026 → Annual leave · 22–24 Dec 2026
- Alasan penolakan → Reason for rejection
- Wajib diisi. {name} melihat alasan ini. → Required. {name} sees this reason.
- Tolak pengajuan → Reject request · Batal → Cancel
- Sample reason: "Tanggal 22–24 Des sudah ada 2 kasir cuti. Bisa geser ke 29–31 Des?" → "Two cashiers are already on leave 22–24 Dec. Could you move to 29–31 Dec?"

Validation: reason required; disable "Tolak pengajuan" while empty. Textarea shown in focused state.

---

## 10.5 Kehadiran / Attendance — `68:9513` (EN `84:11685`), 390, tab Kehadiran

```
Header: "Kehadiran" · spacer · bell
Body gap12
  Date stepper row h32, gap6: Tombol Sekunder icon-only (31x32, ikon/chevronLeft) · date pill (fill, radius --radius-md, border 1 --border-default, ikon/calendar + T13M, centered) · icon button ikon/chevronRight
  Counter row 4 tiles, gap6 (each fill)
    Tile p8, gap4, radius --radius-md, border 1 --border-default: label row (6x6 square radius 2 + 12 --text-secondary, gap5) / value Inter 18 Medium
    Masuk (green) 38 · Telat (yellow) 3 · Belum (red) 3 · Tanda (--icon-secondary) 3
  Section label "Perlu perhatian" T13M --text-secondary
  List card: person rows with Lencana + ikon/chevronRight
Tab Bar Admin (Kehadiran active)
```
Strings (ID → EN)
- Kehadiran → Attendance
- Rab, 10 Des 2026 → Wed, 10 Dec 2026 (short date)
- Masuk → Sign in (EN page; "Clocked in" matches 10.1 — confirm) · Telat → Late · Belum → Not yet · Tanda → Flags
- Perlu perhatian → Needs attention
- Row subs: Belum absen · shift pagi 08.00 → Not clocked in · morning shift 08:00 · 08.21 · di luar lokasi 340 m → 08:21 · off-site 340 m · 07.58 · tanpa lokasi → 07:58 · no location · Belum absen pulang kemarin → Didn't clock out yesterday
- Badges: Belum hadir → Not in yet (Merah) · Terlambat → Late (Kuning) · Hadir → Present (Hijau) · Belum pulang → Not out yet (Biru)
- Sample people: Agus Pratama, Nur Aisyah, Fajar Nugroho, Bayu Firmansyah, Lukman Hakim (sample)

Behavior: chevrons change day; row → attendance detail (laptop 04.2 equivalent).

---

## 10.6 Lainnya / More — `68:9650` (EN `84:11766`), 390, tab Lainnya

```
Header: "Lainnya" (no right action)
Body gap12
  Account card p12, gap12, radius --radius-lg, border 1 --border-default: avatar 40 circle bg --bg-active (initials 12 Medium) · [name 14 Medium / "Admin · {business}" 12 --text-secondary]
  Menu card: rows h52, px14, gap12: icon 16 · label 14 (fill) · meta 13 --text-secondary · ikon/chevronRight
  Section label "Tampilan" T13M --text-secondary
  Segmented h40 (segments h34): "Kelola usaha" (active) | "Akun saya"
  Helper 12 --text-secondary
  spacer (push to bottom)
  Sign-out button full width h44, radius --radius-md, border 1 --border-default, bg --bg-surface: ikon/logout + 14 --status-red-text
Tab Bar Admin (Lainnya active)
```
Strings (ID → EN)
- Lainnya → More
- Admin · Toko Maju Jaya (same; sample business) · Hendra Wijaya HW (sample)
- Gaji → Payroll · Desember · draf → December · draft (meta = current period + status)
- Pengumuman → Announcements · {n} terbit → {n} published
- Pengaturan → Settings (no meta)
- Tampilan → View
- Kelola usaha → Manage business · Akun saya → My account
- Akun saya: absen, cuti, dan slip milikmu sendiri. → My account: your own attendance, leave and payslips.
- Keluar → Sign out

Behavior: "Akun saya" switches the admin into the employee app (09.x tabs) for their own data; same toggle as the laptop sidebar account row.

---

## 10.7 Gaji / Payroll — `68:9734` (EN `84:11805`), 390, pushed page (no tab bar)

```
Header: ikon/arrowLeft + "Gaji Desember 2026" Inter 17 Medium
Body gap12
  Status row gap8: Lencana Kuning "Draf" · "45 dari 46 terisi" 13 --text-secondary · spacer · Tombol Sekunder icon-only (31x30, ikon/repeat = copy from last period)
  Total bar p12/14, radius --radius-lg, bg --bg-muted, space-between: "Total dibayarkan" 13 --text-secondary · amount Space Mono 15 --text-primary
  Employee card p12, gap8, radius --radius-lg, border 1 --border-default
    Top row gap10: avatar 28 · name 14 Medium (fill) · take-home Space Mono 13 --text-primary (or Lencana Kuning "Belum diisi" when empty)
    Breakdown row 3 equal columns gap8: label 12 --text-secondary / value Space Mono 12 --text-body
    Reference notes line 12 --text-secondary (catatan pendamping; never changes amounts)
  (empty card: only top row + notes line)
  spacer
  Tombol Primer HP full width "Terbitkan slip"
```
Strings (ID → EN)
- Gaji {bulan} {tahun} → {Month} {year} payroll (sample Desember 2026 → December 2026)
- Draf → Draft · {n} dari {total} terisi → {n} of {total} filled
- Total dibayarkan → Total paid out
- Pokok → Base · Tunjangan → Allowances · Potongan → Deductions
- Belum diisi → Not filled (Kuning)
- Reference note fragments: {n} hadir → {n} present · {n} telat → {n} late · {n} sakit → {n} sick · lembur {n} j → overtime {n} h · reimburse Rp120.000 → reimburse Rp120,000
- Terbitkan slip → Publish payslips
- Money format: ID "Rp4.350.000" / "4.000.000" → EN "Rp4,350,000" / "4,000,000" (integer Rupiah; breakdown values without "Rp")
- Sample: total Rp158.400.000; Rina Wulandari 4.000.000 + 500.000 − 150.000 = Rp4.350.000 "7 hadir · 1 telat"; Fajar Nugroho 2.800.000 + 150.000 − 0 = Rp2.950.000; Maya Putri MP not filled "6 hadir · 2 sakit"

Behavior: tap card → edit employee pay (laptop 06.3 equivalent); "Terbitkan slip" → confirm (06.4 equivalent).
