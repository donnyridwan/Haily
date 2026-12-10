# 05 Pengajuan / Requests (laptop 05.1–05.6) + HP Karyawan 09.14–09.23, 09.33

Source: Figma `JNdFjAreICfOeiLakvgKcE`, page Trackly (ID), strings from Trackly EN (section `84:6475` and `84:9888`).
Notation: sizes in px; colors are token names from `docs/design/tokens.css`. Default text = Inter 14/20 Regular `--text-primary`.
"T13M" = Inter 13 Medium, "T12" = Inter 12 Regular. Mono = Space Mono (`--font-mono`). "(sample)" = sample data, not a UI string.
Buttons: all have shadow `--shadow-xs`. Laptop md = h32 radius `--radius-button`, icon 15, pl9 pr11 gap6; sm = h26 px11. Phone (Ukuran=HP) = h44 radius `--radius-button-lg`, px16, T14M.

## Shared laptop pieces (05.1–05.6)

```
Frame 1280x832 bg --bg-surface, row
  Sidebar 220 (component), active "Pengajuan" (ikon/inbox) with count badge "5"
  Main (fill) column
    Header h50 px20 gap8 center, border-bottom 1 --border-default
      Title T18M "Pengajuan" · count chip px6 py2 radius 5 bg --bg-muted border 1 --border-subtle T11M --text-body "5"
      spacer · bell button 32x32 radius --radius-md (ikon/bell 18 + 7x7 dot --status-red-text at x19 y6)
    Toolbar h56 px20 gap8 center, border-bottom 1 --border-default
      Segmented control: p3 gap2 radius 9 bg --bg-muted; item h28 px12 radius 7
        active: bg --bg-surface + shadow-xs, T14M --text-primary · inactive: 14 --text-secondary
        items: "Menunggu 5" | "Selesai"
      Filter chip "Jenis" (ikon/layers 14) · chip "Lokasi" (ikon/mapPin 14)
        chip: h28 pl8 pr9 gap6 radius 7 bg --bg-muted border 1 --border-subtle, 14 --text-body
      spacer · Tombol Primer md, ikon/plus: "Buat atas nama karyawan"
    Body (fill) row
      List 410 wide, p8, column, border-right 1 --border-default
      Detail (fill) column
```

List item (p12 gap10 radius --radius-md; selected = bg --bg-muted no border; others = border-bottom 1 --border-subtle)
```
Avatar 28 circle, initials T10M --text-body, bg tint (--tint-purple / --tint-blue / --tint-red / --tint-green, rotate per person)
Text column gap3 (fill)
  Row: name T14M (fill, ellipsis) · relative time T12 --text-secondary
  Title 14 --text-primary ellipsis ("<Jenis> · <tanggal>")
  Summary 13/18 --text-secondary single line ellipsis
  Bottom row pt4 gap6 center: Lencana · spacer · Tombol Sekunder sm "Tolak" · Tombol Primer sm "Setujui"
```
Lencana colors by type: Cuti = Hijau, Reimbursement = Biru, Lembur = Kuning, Sakit/Izin = Abu. (Lencana = 7x7 square dot radius 2 + 13/18 --text-body label, gap6, no background.)

Detail header h64 px24 gap10 center, border-bottom 1 --border-default:
avatar 32 (T12M) · column [name T14M; meta 13 --text-secondary] (fill) · actions.
Detail body p24/28, column gap18. Key-value rows gap10: row gap16, label col 150 wide 14 --text-secondary, value 14 --text-primary.
Divider 1px --border-subtle. Section title T15M. Note box: p10/12 gap8 radius --radius-md bg --bg-subtle border 1 --border-subtle, icon 15 + 13/18 --text-body.

---

## 05.1 Pengajuan · kotak masuk / Requests · inbox — `58:4887` (EN `84:6476`), 1280

Layout: shared shell. Segment "Menunggu 5" active. First list item selected; detail shows it.
```
List items (5): RW Cuti(Hijau) · FN Reimbursement(Biru) · NA Cuti(Hijau) · MP Sakit(Abu) · BS Lembur(Kuning)
Detail header: avatar RW (--tint-purple) · name + meta · Tombol Sekunder md ikon/x "Tolak" · Tombol Primer md ikon/check "Setujui"
Detail body:
  Title T18M "Cuti tahunan · 3 hari kerja"
  KV rows: Tanggal / Jenis / Sisa cuti / Jadwal terdampak / Bersamaan
  Divider · "Alasan" T15M · reason 14 --text-body (wraps)
  Note box ikon/info (--icon-secondary)
```

Strings (ID → EN)
- Pengajuan → Requests · Menunggu 5 → Pending 5 · Selesai → Done · Jenis → Type · Lokasi → Location
- Buat atas nama karyawan → Create for an employee · Tolak → Reject · Setujui → Approve
- Time stamps: 16 mnt → 16 min · 1 jam → 1 hr · 2 jam → 2 hrs · Kemarin → Yesterday
- Types (Lencana + titles): Cuti → Leave · Cuti tahunan → Annual leave · Reimbursement → Reimbursement · Sakit → Sick · Lembur → Overtime
- Item titles (sample dates): Cuti tahunan · 22–24 Des → Annual leave · 22–24 Dec · Reimbursement · Rp120.000 → Reimbursement · Rp120,000 · Lembur · 9 Des 17.00–20.00 → Overtime · 9 Dec 17:00–20:00
- Item summaries (sample): Liburan keluarga ke Yogyakarta. Sisa cuti 9 → 6 hari. → Family holiday to Yogyakarta. Leave balance 9 → 6 days. · Transportasi: parkir & tol antar barang ke Bekasi. → Transport: parking & tolls for a delivery to Bekasi. · Pulang kampung. Melebihi sisa cuti 3 hari. → Visiting hometown. Exceeds leave balance by 3 days. · Demam. Surat dokter terlampir. → Fever. Doctor's note attached. · Bongkar muat stok akhir tahun. → Year-end stock loading and unloading.
- Names (sample): Rina Wulandari, Fajar Nugroho, Nur Aisyah, Maya Putri, Budi Santoso
- Detail meta: Kasir · Toko Pusat · diajukan 16 menit lalu dari HP → Cashier · Main Store · submitted 16 min ago from phone
- Cuti tahunan · 3 hari kerja → Annual leave · 3 work days
- Tanggal → Dates · Jenis → Type · Sisa cuti → Leave balance · Jadwal terdampak → Affected schedule · Bersamaan → Overlapping
- Sen, 22 Des – Rab, 24 Des 2026 → Mon, 22 Dec – Wed, 24 Dec 2026 (sample)
- Cuti tahunan · memotong jatah → Annual leave · deducted from allowance
- 9 hari → 6 hari kalau disetujui → 9 days → 6 days if approved
- 3 shift pagi di Toko Pusat → 3 morning shifts at Main Store (sample)
- Tidak ada kasir lain yang cuti di tanggal ini → No other cashier is on leave on these dates
- Alasan → Reason
- Liburan keluarga ke Yogyakarta selama libur sekolah. Sudah minta Maya dan Siti menggantikan shift pagi. → Family holiday to Yogyakarta during school break. Maya and Siti have agreed to cover the morning shifts. (sample)
- Setelah disetujui, jatah cuti Rina berkurang dan 22–24 Des tercatat Cuti di rekap kehadiran. Rina mendapat pemberitahuan. → Once approved, Rina's allowance is reduced and 22–24 Dec is recorded as Leave in attendance. Rina gets notified.

Components: Sidebar, segmented control, filter chips, Tombol Primer/Sekunder md+sm, Lencana Hijau/Biru/Kuning/Abu, ikon/bell, layers, mapPin, plus, x, check, info.
States: list item selected/unselected; segment Pending/Done (05.3); empty (05.6). Phone version is 10.3 (cards).

---

## 05.2 Pengajuan · melebihi sisa cuti / Requests · exceeds balance — `58:5163` (EN `84:6633`), 1280

Layout: same as 05.1, but list item 3 (NA, Cuti) is selected (bg --bg-muted); item 1 has border-bottom only.
```
Detail header: avatar NA (--tint-red) · name · meta · Tolak (ikon/x) · Setujui (ikon/check)
Detail body gap18:
  Title T18M "Cuti tahunan · 5 hari kerja"
  Warning box p10/12 gap8 radius --radius-md bg --status-yellow-bg (no border)
    ikon/triangle 15 (--status-yellow-text) + 13/18 --status-yellow-text
  KV rows (label 150): Tanggal / Jenis / Sisa cuti / Jadwal terdampak
  Divider · "Alasan" T15M · reason 14 --text-body
  Hint 13 --text-secondary (no box)
```

Strings (ID → EN)
- Kasir · Cabang Timur · diajukan 2 jam lalu → Cashier · East Branch · submitted 2 hrs ago
- Cuti tahunan · 5 hari kerja → Annual leave · 5 work days
- Melebihi sisa cuti. Nur Aisyah punya 2 hari, pengajuan ini 5 hari. Kalau disetujui, sisa cuti jadi −3 hari. → Exceeds leave balance. Nur Aisyah has 2 days and this request is 5. If approved, her balance becomes −3 days.
- Sen, 15 Des – Jum, 19 Des 2026 → Mon, 15 Dec – Fri, 19 Dec 2026 (sample)
- Cuti tahunan · memotong jatah → Annual leave · deducted from allowance
- 2 hari → −3 hari → 2 days → −3 days (use U+2212 minus)
- 5 shift siang di Cabang Timur → 5 afternoon shifts at East Branch (sample)
- Pulang kampung ke Garut, ada acara keluarga. → Going home to Garut for a family event. (sample)
- Pilihan lain: tolak dengan alasan, atau minta Nur mengubah sebagian hari jadi izin. → Other options: reject with a reason, or ask Nur to change some days to personal leave.
- Rest as 05.1.

Business rule shown: approving over balance is allowed; balance goes negative. Approve button stays enabled.

---

## 05.3 Pengajuan · reimbursement disetujui / Requests · approved reimbursement — `58:5436` (EN `84:6787`), 1280

Layout: segment "Selesai" active (bg --bg-surface, T14M); "Menunggu 5" inactive. Done-list items have no buttons (bottom row: Lencana only). First item selected.
```
List items (Done): FN Reimbursement · BS Lembur · FN Lembur · MP Izin · RW Sakit — summary line is the decision text
Detail header: avatar FN (--tint-blue) · name+meta · Lencana Hijau "Disetujui"
  · Tombol Sekunder md ikon/x "Batalkan" · Tombol Primer md ikon/banknote "Tandai sudah dibayar"
Detail body gap18:
  Title T18M "Reimbursement transportasi · Rp120.000"
  Row gap20:
    Receipt photo box 200x260 radius --radius-lg bg --bg-muted border 1 --border-default, centered column gap8:
      ikon/receipt 34 (--icon-secondary) + "Foto nota" T12 --text-secondary  (real app: the photo, click to enlarge)
    Column (fill) gap16:
      KV rows (label col 120): Kategori / Tanggal / Nominal / Keterangan (wraps) / Status bayar (Lencana Kuning "Belum dibayar")
      Note box ikon/wallet 15
```

Strings (ID → EN)
- Done-list summaries: Disetujui Hendra · belum dibayar → Approved by Hendra · unpaid · Disetujui Siti → Approved by Siti · Ditolak: tidak ada tugas lembur → Rejected: no overtime assigned (sample reason) · Dibatalkan oleh Maya → Cancelled by Maya · Dibuat Admin atas nama Rina → Created by Admin for Rina
- Lencana: Disetujui → Approved (Hijau) · Ditolak → Rejected (Merah) · Dibatalkan → Cancelled (Abu) · Belum dibayar → Unpaid (Kuning)
- Item titles: Lembur · 5 Des 17.00–19.00 → Overtime · 5 Dec 17:00–19:00 · Lembur · 5 Des → Overtime · 5 Dec · Izin · 2 Des → Personal leave · 2 Dec · Sakit · 28 Nov → Sick · 28 Nov; times 6 Des → 6 Dec, 1 Des → 1 Dec, 28 Nov
- Kurir · Cabang Timur · disetujui Hendra, 10 Des 09.12 → Courier · East Branch · approved by Hendra, 10 Dec 09:12
- Batalkan → Cancel · Tandai sudah dibayar → Mark as paid
- Reimbursement transportasi · Rp120.000 → Transport reimbursement · Rp120,000
- Foto nota → Receipt photo · Kategori → Category · Transportasi → Transport · Tanggal → Dates (EN page; should be "Date") · Nominal → Amount · Keterangan → Description · Status bayar → Payment status
- Sen, 8 Des 2026 → Mon, 8 Dec 2026 (sample) · Rp120.000 → Rp120,000
- Parkir Rp20.000 dan tol Rp100.000 antar barang ke pelanggan di Bekasi. → Parking Rp20,000 and tolls Rp100,000 delivering to a customer in Bekasi. (sample)
- Nominal ini tampil sebagai catatan di layar Gaji Desember sampai ditandai sudah dibayar. Tidak menambah gaji otomatis. → This amount shows as a note on the December Payroll screen until marked as paid. It isn't added to pay automatically.

Components: Lencana Hijau/Merah/Abu/Kuning, Tombol Sekunder/Primer md, ikon/x, banknote, receipt, wallet.
Rule: reimbursement never changes pay amounts; it is a reference note until marked paid.

---

## 05.4 Pengajuan · tolak / Requests · reject — `58:5704` (EN `84:6928`), 1280

Layout: 05.1 underneath + scrim + centered dialog.
```
Scrim full frame --scrim
Dialog 460 wide (h~282), centered (x410 y275), p20 gap16, radius 12, bg --bg-surface, border 1 --border-default,
  shadows: 0 16 40 + 0 1 3 (soft)
  Header row gap10: column gap4 [title T17M; subtitle 13 --text-secondary] (fill) · ikon/x 18 close
  Field "Alasan penolakan": label T13M (gap6) → textarea h88 pt10 pl11 pr10 radius --radius-md bg --bg-surface,
    border 1 --icon-primary (focused state) → helper T12 --text-secondary
  Actions row gap8 justify end: Tombol Sekunder md "Batal" · Tombol Bahaya md ikon/x "Tolak pengajuan"
    (Bahaya = bg --status-red-text, text --text-inverse T14M)
```

Strings (ID → EN)
- Tolak cuti Rina Wulandari? → Reject Rina Wulandari's leave? (pattern "Tolak {jenis} {nama}?")
- Cuti tahunan · 22–24 Des 2026 → Annual leave · 22–24 Dec 2026
- Alasan penolakan → Reason for rejection
- Tanggal 22–24 Des sudah ada 2 kasir cuti. Bisa geser ke 29–31 Des? → Two cashiers are already on leave 22–24 Dec. Could you move to 29–31 Dec? (sample input)
- Wajib diisi. Rina melihat alasan ini di aplikasinya. → Required. Rina sees this reason in her app.
- Batal → Cancel · Tolak pengajuan → Reject request

Inputs: textarea, required (submit disabled while empty), autofocus. Dialog closes on x / Batal / Esc.

---

## 05.5 Pengajuan · buat atas nama karyawan / Requests · create for employee — `58:5885` (EN `84:7105`), 1280

Layout: 05.1 underneath + scrim + right side panel.
```
Scrim full frame --scrim (Figma file mis-positions it at x1180; build it full-screen as in 05.4)
Side panel 460 wide, full height, right edge, bg --bg-surface, border-left 1 --border-default, shadows as dialog, column
  Header h56 px20 gap10 center border-bottom 1 --border-default: title T16M (fill) · ikon/x 18
  Body (fill) p20 column gap16
    Select "Karyawan": label T13M → box h38 pl11 pr10 radius --radius-md border 1 --border-default, value 14 + ikon/chevronDown 15
    "Jenis": label T13M → segmented full width (4 equal items, T13; active T13M on --bg-surface)
       Cuti | Izin/sakit (active) | Lembur | Reimburse
    Select "Jenis izin" (shown for Izin/sakit) → "Sakit"
    Row gap12: date "Mulai" (ikon/calendar 15 + value) | date "Selesai" — each 50%
    Textarea "Alasan" h88
    File "Lampiran" + "(opsional)" 13 --text-secondary → box h38 ikon/paperclip 15 + filename
    Note box ikon/info
  Footer h64 px20 gap8 justify end border-top 1 --border-default:
    Tombol Sekunder md "Batal" · Tombol Primer md ikon/check "Simpan & setujui"
```

Strings (ID → EN)
- Buat pengajuan atas nama karyawan → Create a request for an employee
- Karyawan → Employees (EN page; should be "Employee")
- Maya Putri · Kasir → Maya Putri · Cashier (sample)
- Jenis → Type · Cuti → Leave · Izin/sakit → Time off · Lembur → Overtime · Reimburse → Reimburse
- Jenis izin → Time-off type · Sakit → Sick
- Mulai → Start · Selesai → Done (EN page; should be "End")
- 10 Des 2026 → 10 Dec 2026 · 11 Des 2026 → 11 Dec 2026 (sample)
- Alasan → Reason · Maya menelepon, demam sejak semalam. → Maya called in, fever since last night. (sample)
- Lampiran → Attachment · (opsional) → (optional) · surat-dokter.jpg → doctors-note.jpg (sample)
- Pengajuan yang dibuat Admin langsung berstatus Disetujui dan tercatat di log aktivitas. → Requests created by an Admin are approved right away and recorded in the activity log.
- Batal → Cancel · Simpan & setujui → Save & approve

Form fields change with Jenis (Cuti: jenis cuti + dates; Lembur: date + start/end time; Reimburse: category, amount Rp, receipt) — mirror 09.17–09.20.

---

## 05.6 Pengajuan · kosong / Requests · empty — `58:6122` (EN `84:7325`), 1280

Layout: shell, header has no count chip; segment "Menunggu" (no number) active. Body = centered empty state (pb80).
```
Empty column gap12 center:
  Icon tile 52x52 radius 14 bg --status-green-bg, ikon/circleCheck 24 (--status-green-text)
  Title T17M --text-primary
  Body 14 --text-secondary centered, max-width 380
  Tombol Sekunder md ikon/history "Lihat yang selesai"
```

Strings (ID → EN)
- Menunggu → Pending · Selesai → Done
- Semua pengajuan sudah diputuskan → All requests have been decided
- Pengajuan baru dari karyawan muncul di sini dan kamu mendapat pemberitahuan. → New requests from employees show up here and you'll be notified.
- Lihat yang selesai → View completed (switches segment to Selesai)

---

## Shared phone pieces (09.x employee app, 390x844)

```
Status bar h44 px28 (placeholder "09.41"/"09:41" T14M; real device status bar in app)
Header h52 px16 gap10 center, border-bottom 1 --border-default
  Tab screens: title T20M (fill) + bell 32x32 (ikon/bell 20, 7x7 red dot at x19 y5)
  Sub-screens: ikon/x 20 (form, close) or ikon/arrowLeft 20 (detail, back) + title T17M
Content p16, column (gap12 lists/detail, gap16 forms)
Tab Bar Karyawan h78: 5 tabs 76 wide, pt10, pb24 safe area, border-top 1 --border-default, bg --bg-surface
  tab = ikon 22 + label 11 (gap4); inactive --icon-secondary / --text-secondary; active --icon-primary + T11M --text-primary
  + 2px x 28 bar --icon-primary at top of active tab
  Beranda→Home (home) · Kehadiran→Attendance (clock) · Pengajuan→Requests (inbox) · Slip→Payslips (wallet) · Profil→Profile (user)
Card: radius --radius-lg, border 1 --border-default, bg --bg-surface
Field: label T13M, gap6; input h38 pl11 pr10 radius --radius-md border 1 --border-default; textarea h88 pt10
Bottom primary button pinned above tab bar / at content bottom (spacer pushes it down)
Bottom sheet: radius 16 16 0 0, p10/16/28, gap14, handle 36x4 radius 2 --border-default centered, title T17M; scrim --scrim full screen
  (Figma places the scrim at y744 by mistake; build it full-screen)
```

---

## 09.14 Pengajuan · daftar / Requests · list — `66:8534` (EN `84:10508`), 390

Layout
```
Header (tab style) "Pengajuan" + bell
Content p16 gap12:
  Balance card p12/14 gap8:
    Row (align bottom) gap6: column gap2 [label 13 --text-secondary; "9" T24M + "dari 12 hari" 13 --text-secondary (gap6, baseline)] · "Reset 1 Jan" T12 --text-secondary right
    Progress h6 radius 3 bg --bg-muted, fill --chart-line (width = remaining/total)
  List card (no padding), rows h58 px12 gap10 center, divider border-bottom 1 --border-subtle (none on last):
    icon tile 30x30 radius --radius-md bg --bg-muted, icon 15 --icon-primary
    column gap2 (fill): title 14 (ellipsis) · meta T12 --text-secondary
    Lencana (right)
  spacer
  Tombol Primer HP full width "Ajukan"
Tab Bar (active Pengajuan)
```
Row icons by type: Cuti ikon/sun · Reimbursement ikon/receipt · Lembur ikon/timer · Sakit ikon/heart · Izin ikon/calendar.

Strings (ID → EN)
- Pengajuan → Requests · Sisa cuti tahunan → Annual leave left · dari 12 hari → of 12 days · Reset 1 Jan → Resets 1 Jan
- Rows (sample data; patterns are real):
  - Cuti tahunan · 22–24 Des → Annual leave · 22–24 Dec / 3 hari · diajukan hari ini → 3 days · submitted today / Menunggu → Pending (Kuning)
  - Reimbursement makan · Rp85.000 → Meal reimbursement · Rp85,000 / 6 Des · belum dibayar → 6 Dec · unpaid / Disetujui → Approved (Hijau)
  - Lembur · 5 Des 17.00–19.00 → Overtime · 5 Dec 17:00–19:00 / 2 jam → 2 hrs / Disetujui
  - Sakit · 28 Nov → Sick · 28 Nov / Surat dokter terlampir → Doctor's note attached / Disetujui
  - Izin · 20 Nov → Personal leave · 20 Nov / Urusan keluarga → Family matters / Ditolak → Rejected (Merah)
  - Izin · 3 Nov → Personal leave · 3 Nov / Dibatalkan sendiri → Cancelled by you / Dibatalkan → Cancelled (Abu)
- Ajukan → Request

Components: Tab Bar Karyawan, Lencana Kuning/Hijau/Merah/Abu, Tombol Primer HP, ikon/sun, receipt, timer, heart, calendar, bell.
States: list (this), empty 09.15, choose-type sheet 09.16. Row tap → detail (09.22 / 09.23).

---

## 09.15 Pengajuan · kosong / Requests · empty — `66:8668` (EN `84:10573`), 390

Layout: as 09.14 with balance card (12 of 12, progress full). List card replaced by empty state (fill, centered column gap10):
icon tile 48x48 radius 14 bg --bg-muted, ikon/inbox 22 (--icon-secondary) · title T16M · body 14 --text-secondary centered, width 280.
Tombol Primer HP "Ajukan" at bottom. Tab Bar active Pengajuan.

Strings (ID → EN)
- Sisa cuti tahunan → Annual leave left · 12 (sample) · dari 12 hari → of 12 days · Reset 1 Jan → Resets 1 Jan
- Belum ada pengajuan → No requests yet
- Ajukan cuti, izin, sakit, lembur, atau reimbursement. Statusnya muncul di sini. → Request leave, time off, sick days, overtime or reimbursement. The status shows up here.
- Ajukan → Request

---

## 09.16 Ajukan · pilih jenis / Request · choose type — `66:8730` (EN `84:10600`), 390

Layout: 09.14 underneath + scrim + bottom sheet (h384, covers tab bar).
```
Sheet: handle · title T17M · options column gap10
  Option card h66 p12 gap12 center radius --radius-lg border 1 --border-default:
    icon tile 36x36 radius 9 bg --bg-muted, icon 18 · column gap2 (fill) [T14M title; 13 --text-secondary hint] · ikon/chevronRight 16
  Options: Cuti (ikon/sun) · Izin atau sakit (ikon/heart) · Lembur (ikon/timer) · Reimbursement (ikon/receipt)
```

Strings (ID → EN)
- Mau mengajukan apa? → What would you like to request?
- Cuti → Leave / Memotong jatah cuti · sisa 9 hari → Deducted from allowance · 9 days left ({n} dynamic)
- Izin atau sakit → Time off or sick / Lampiran surat dokter opsional → Doctor's note optional
- Lembur → Overtime / Jam mulai dan selesai → Start and end time
- Reimbursement → Reimbursement / Nominal dan foto nota → Amount and receipt photo

Behavior: tap option → full-screen form 09.17–09.20. Tap scrim / drag down → close.

---

## 09.17 Ajukan · cuti / Request · leave — `66:8849` (EN `84:10699`), 390

Layout (no tab bar, form)
```
Header: ikon/x 20 (close) + title T17M
Content p16 gap16:
  Select "Jenis cuti" (value + ikon/chevronDown 15)
  Row gap10: date "Mulai" (ikon/calendar 15 + "Sen, 22 Des") | date "Selesai" — 174 each
  Summary bar h40 p10/12 radius --radius-md bg --bg-muted, space-between: T14M work days · 13 --text-secondary remaining
  Textarea "Alasan"
  spacer
  Tombol Primer HP "Kirim pengajuan"
```

Strings (ID → EN)
- Ajukan cuti → Request leave · Jenis cuti → Leave type · Cuti tahunan → Annual leave
- Mulai → Start · Selesai → Done (EN page; should be "End")
- Sen, 22 Des → Mon, 22 Dec · Rab, 24 Des → Wed, 24 Dec (sample)
- 3 hari kerja → 3 work days · Sisa jadi 6 hari → 6 days left after ({n} computed: work days excluding off days, balance − n)
- Alasan → Reason · Liburan keluarga ke Yogyakarta. → Family holiday to Yogyakarta. (sample)
- Kirim pengajuan → Submit request

Inputs: select (leave types from settings), 2 date pickers (end ≥ start), textarea. If n > balance show warning like 05.2 (not drawn).

---

## 09.18 Ajukan · izin atau sakit / Request · time off or sick — `66:8897` (EN `84:10735`), 390

Layout
```
Header ikon/x + "Ajukan izin atau sakit"
Content p16 gap16:
  "Jenis" label T13M → segmented full width 2 items (h28 each; active T14M on --bg-surface): Sakit (active) | Izin
  Row gap10: date Mulai | date Selesai (ikon/calendar)
  Textarea "Alasan"
  "Surat dokter" + "(opsional)" → attachment row h62 p10 gap10 radius --radius-md border 1 --border-default:
     thumb 40x40 radius --radius-sm bg --bg-muted (ikon/image 18) · column [filename 14; size T12 --text-secondary] (fill) · ikon/x 16 remove
  spacer · Tombol Primer HP "Kirim pengajuan"
```

Strings (ID → EN)
- Ajukan izin atau sakit → Request time off or sick leave
- Jenis → Type · Sakit → Sick · Izin → Personal leave
- Mulai → Start · Selesai → Done (EN page; should be "End") · Rab, 10 Des → Wed, 10 Dec · Kam, 11 Des → Thu, 11 Dec (sample)
- Alasan → Reason · Demam sejak semalam. → Fever since last night. (sample)
- Surat dokter → Doctor's note · (opsional) → (optional) · surat-dokter.jpg → doctors-note.jpg · 840 KB (sample)
- Kirim pengajuan → Submit request

Attachment: camera or file picker (documents may come from gallery; only selfies are camera-only). Empty state of field not drawn — use a dashed "add" box like 09.20.

---

## 09.19 Ajukan · lembur / Request · overtime — `66:8958` (EN `84:10780`), 390

Layout
```
Header ikon/x + "Ajukan lembur"
Content p16 gap16:
  Date "Tanggal" full width (ikon/calendar)
  Row gap10: time "Mulai" (ikon/clock 15 + "17.00") | time "Selesai"
  Summary bar (bg --bg-muted): T14M hours · 13 --text-secondary context
  Textarea "Keterangan"
  Note box ikon/info
  spacer · Tombol Primer HP "Kirim pengajuan"
```

Strings (ID → EN)
- Ajukan lembur → Request overtime · Tanggal → Dates (EN page; should be "Date") · Sel, 9 Des 2026 → Tue, 9 Dec 2026 (sample)
- Mulai → Start · Selesai → Done (EN page; should be "End") · 17.00 → 17:00 · 20.00 → 20:00 (sample; ID uses ".", EN ":")
- 3 jam lembur → 3 hrs overtime · Setelah shift pagi → After morning shift (context from schedule)
- Keterangan → Description · Bongkar muat stok akhir tahun di gudang. → Year-end stock loading and unloading at the warehouse. (sample)
- Jam lembur yang disetujui tampil sebagai catatan di gaji, tidak dihitung otomatis. → Approved overtime appears as a note on payroll and isn't calculated automatically.
- Kirim pengajuan → Submit request

Rule: end before start = overnight (crosses midnight); compute hours across day boundary.

---

## 09.20 Ajukan · reimbursement / Request · reimbursement — `66:9011` (EN `84:10819`), 390

Layout
```
Header ikon/x + "Ajukan reimbursement"
Content p16 gap16:
  Select "Kategori"
  Row gap10: date "Tanggal" (174) | money "Nominal" (174): prefix "Rp" box 39 wide bg --bg-muted border-right 1 --border-default, value 14
  "Foto nota" T13M → row gap10 of tiles 96x120 radius --radius-md:
     photo tile bg --bg-muted border 1 --border-default (placeholder ikon/receipt 24 + filename T11 --text-secondary)
     add tile border 1 dashed --border-default: ikon/camera 20 + "Foto lagi" T12 --text-secondary
  Textarea "Keterangan"
  spacer · Tombol Primer HP "Kirim pengajuan"
```

Strings (ID → EN)
- Ajukan reimbursement → Request reimbursement
- Kategori → Category · Transportasi → Transport
- Tanggal → Dates (EN page; should be "Date") · Sen, 8 Des → Mon, 8 Dec (sample)
- Nominal → Amount · Rp · 120.000 → 120,000 (sample; integer Rupiah, thousands separator per locale)
- Foto nota → Receipt photo · nota-tol.jpg → toll-receipt.jpg (sample) · Foto lagi → Retake
- Keterangan → Description · Parkir dan tol antar barang ke Bekasi. → Parking and tolls for a delivery to Bekasi. (sample)
- Kirim pengajuan → Submit request

---

## 09.21 Pengajuan terkirim / Request sent — `66:9067` (EN `84:10862`), 390

Layout (no header, no tab bar)
```
Content pt64 px20 pb20 column gap14 center:
  Circle 56 bg --bg-inverse, ikon/send 24 (--icon-inverse)
  Title T22M centered
  Body 14 --text-secondary centered
  Summary card 350 wide p14 gap8:
    Row: title T14M (fill) · Lencana Kuning "Menunggu"
    13 --text-secondary line ×2
  spacer
  Tombol Sekunder HP full "Lihat pengajuan"
  Tombol Primer HP full "Kembali ke beranda"
```

Strings (ID → EN)
- Pengajuan terkirim → Request sent
- Admin mendapat pemberitahuan. Kamu juga diberi tahu saat ada keputusan. → Your Admin has been notified. You'll be notified when there's a decision.
- Cuti tahunan · 22–24 Des → Annual leave · 22–24 Dec (sample) · Menunggu → Pending
- 3 hari kerja · sisa cuti jadi 6 hari kalau disetujui → 3 work days · 6 days left if approved
- Selama masih menunggu, kamu bisa membatalkannya. → You can cancel it while it's pending.
- Lihat pengajuan → View request · Kembali ke beranda → Back to home

---

## 09.22 Pengajuan · detail menunggu / Request · pending detail — `67:8774` (EN `84:10879`), 390

Layout (no tab bar)
```
Header ikon/arrowLeft 20 + title T17M (request type)
Content p16 gap12:
  Status row: Lencana Kuning "Menunggu" · spacer · 13 --text-secondary submitted time
  Detail card p14 gap10: KV rows gap10, label col 90 (14 --text-secondary), value 14
  Timeline card p14: steps row gap12
    rail 22 wide: dot 22 circle + connector 2x22 --border-default under non-last steps
      done dot bg --bg-inverse with ikon/check 12 (--icon-inverse); pending dot bg --bg-muted with ikon/clock 12 (--icon-secondary)
    text column gap2 pt2 pb12: T14M step · T12 --text-secondary time/hint
  spacer
  Tombol Sekunder HP full "Batalkan pengajuan" → opens 09.33
```

Strings (ID → EN)
- Cuti tahunan → Annual leave · Menunggu → Pending
- Diajukan hari ini 07.30 → Submitted today 07:30
- Tanggal → Dates · 22–24 Des 2026 → 22–24 Dec 2026 (sample)
- Lama → Duration · 3 hari kerja → 3 work days
- Sisa cuti → Balance · 9 → 6 hari → 9 → 6 days
- Alasan → Reason · Liburan keluarga ke Yogyakarta. → Family holiday to Yogyakarta. (sample)
- Terkirim → Sent · Hari ini 07.30 → Today 07:30
- Menunggu keputusan Admin → Waiting for Admin decision · Biasanya diputuskan di hari yang sama → Usually decided the same day
- Batalkan pengajuan → Cancel request

---

## 09.23 Pengajuan · detail ditolak / Request · rejected detail — `67:8828` (EN `84:10925`), 390

Layout: as 09.22 with:
```
Status row: Lencana Merah "Ditolak" · decided time
Admin reason box p12/14 gap4 radius --radius-lg bg --status-red-bg: T13M --status-red-text label · 14 --text-primary reason
Detail card KV: Tanggal / Jenis / Alasan
Timeline: Terkirim (done, check) → "Ditolak Hendra" dot bg --status-red-text with ikon/x 12 (--icon-inverse)
spacer · Tombol Primer HP "Ajukan lagi dengan tanggal lain" (opens form prefilled)
```

Strings (ID → EN)
- Izin → Personal leave (header + type)
- Ditolak → Rejected · Diputuskan 20 Nov 10.12 → Decided 20 Nov 10:12
- Alasan dari Hendra → Reason from Hendra ({admin name})
- Hari itu ada 2 kasir izin. Bisa geser ke Sabtu? → Two cashiers are already off that day. Could you move it to Saturday? (sample)
- Tanggal → Dates · Jum, 20 Nov 2026 → Fri, 20 Nov 2026 (sample) · Jenis → Type · Izin · 1 hari → Personal leave · 1 day
- Alasan → Reason · Urusan keluarga. → Family matters. (sample)
- Terkirim → Sent · 19 Nov 21.04 → 19 Nov 21:04 · Ditolak Hendra → Rejected by Hendra · 20 Nov 10.12 → 20 Nov 10:12
- Ajukan lagi dengan tanggal lain → Request again with another date

---

## 09.33 Pengajuan · konfirmasi batal / Requests · confirm cancel — `67:9476` (EN `84:11321`), 390

Layout: 09.22 underneath + scrim + bottom sheet (h238).
```
Sheet: handle · title T17M · column gap10:
  body 14 --text-body
  Tombol Primer HP full "Ya, batalkan"
  Tombol Sekunder HP full "Tidak jadi"
```

Strings (ID → EN)
- Batalkan pengajuan cuti? → Cancel leave request? (pattern with request type)
- Cuti tahunan 22–24 Des akan berstatus Dibatalkan. Kamu bisa mengajukan lagi kapan saja. → Annual leave 22–24 Dec will be marked Cancelled. You can request again anytime.
- Ya, batalkan → Yes, cancel · Tidak jadi → Keep it

Rule: only pending requests can be cancelled by the employee; result status Dibatalkan/Cancelled (Lencana Abu), list meta "Dibatalkan sendiri"/"Cancelled by you".
