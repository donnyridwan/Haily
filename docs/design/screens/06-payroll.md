# 06 Gaji / Payroll (laptop 06.1–06.6) + HP Karyawan 09.24–09.26

Source: Figma `JNdFjAreICfOeiLakvgKcE`, page Trackly (ID), strings from Trackly EN (section `84:7361` and `84:9888`).
Notation: sizes in px; colors are token names from `docs/design/tokens.css`. Default text = Inter 14/20 Regular `--text-primary`.
"T13M" = Inter 13 Medium. Mono = Space Mono Regular (`--font-mono`) — all amounts and counts in tables. "(sample)" = sample data.
Buttons have shadow `--shadow-xs`. Laptop md = h32 radius `--radius-button`, icon 15, pl9 pr11 gap6. Phone HP = h44 radius `--radius-button-lg`.
Money: integer Rupiah. ID format "4.350.000" / "Rp4.350.000"; EN format "4,350,000" / "Rp4,350,000". Table cells omit "Rp"; totals cards include it.

## Shared laptop pieces (06.x)

```
Frame 1280x832 bg --bg-surface, row
  Sidebar 220 (component), active "Gaji" (ikon/wallet)
  Main (fill) column
    Header h50 px20 gap8 center, border-bottom 1 --border-default
      06.1: title T18M "Gaji"
      06.2+: breadcrumb "Gaji" 18 Regular --text-secondary · ikon/chevronRight 14 · period T18M --text-primary
      spacer · bell 32x32 (ikon/bell 18 + red dot 7x7 --status-red-text at x19 y6)
    Toolbar 1 h56 px20 gap8 center, border-bottom 1 --border-default
    Toolbar 2 h52 px20 gap8 center, border-bottom 1 --border-default (period screens):
      Search box 220x30 pl9 pr9 gap7 radius 7 border 1 --border-default (no fill): ikon/search 14 + placeholder 14 --text-tertiary
      Chip "Lokasi: Semua" h28 pl8 pr9 gap6 radius 7 bg --bg-muted border 1 --border-subtle: ikon/mapPin 14, "Lokasi:" 14 --text-body, "Semua" T14M
      spacer · hint 13 --text-secondary
```

Period table (06.2–06.6), full width, no outer card:
```
Head row h38 px20 gap16, border-bottom 1 --border-subtle, labels 14 --text-secondary
Columns: Nama 210 | Gaji pokok 100 (right) | Tunjangan 90 (right) | Potongan 84 (right) | Diterima 104 (right)
         | Catatan pendamping 320 (pl56) | action 16   (published: notes 266 + action 70)
Body row h52 px20 gap16 center, border-bottom 1 --border-subtle
  Nama: avatar 24 circle (initials T9M --text-body, tint bg) gap8 + name 14
  Numbers: Mono 13/16; Gaji pokok/Tunjangan/Potongan --text-body, Diterima --text-primary
  Notes: column — line1 14 --text-primary ("8 hadir · 0 telat · 0 alfa"), line2 T12 --text-secondary ("Lembur 4 j" or "–")
  Action: draft = ikon/more 16 (row menu: Ubah gaji); published = "Slip" T13M + ikon/chevronRight 14
  Unfilled row: Gaji pokok cell shows "Belum diisi" 14 --status-yellow-text, other numbers "–" --text-secondary
Total row h48 px20 gap16 bg --bg-subtle border-bottom 1 --border-default:
  label 14 --text-secondary (210) · Mono 13 --text-primary totals aligned under number columns
```

---

## 06.1 Gaji · daftar periode / Payroll · periods — `60:5615` (EN `84:7362`), 1280

Layout
```
Header: title "Gaji" (no breadcrumb)
Toolbar: "Periode bulanan" 14 --text-body · spacer · Tombol Primer md ikon/plus "Buka periode Januari 2027"
Table (no toolbar 2):
  Head h38: Periode 190 | Status 150 | Karyawan 100 (right) | Total diterima 160 (right) | Diterbitkan 200 | action 140 (right)
  Row h52 px20 gap16:
    Periode: ikon/calendar 14 gap8 + month 14
    Status: Lencana
    Karyawan: Mono 13; Total diterima: Mono 13 --text-primary
    Diterbitkan: 14 --text-body ("1 Des 2026 · Hendra") or 14 --text-secondary for draft
    Action: draft → "Lanjutkan" T13M + ikon/chevronRight 14; published → Tombol Hantu md ikon/download "Rekap" (h28, no bg/border, --text-body)
```
Lencana: Draf = Kuning · Diterbitkan = Hijau · Diterbitkan · dikoreksi = Biru.

Strings (ID → EN)
- Gaji → Payroll · Periode bulanan → Monthly periods
- Buka periode Januari 2027 → Open January 2027 period (pattern "Buka periode {bulan tahun}")
- Periode → Period · Status → Status · Karyawan → Employees · Total diterima → Total take-home · Diterbitkan → Published
- Draf → Draft · Diterbitkan → Published · Diterbitkan · dikoreksi → Published · corrected
- Belum · 45 dari 46 terisi → Not yet · 45 of 46 filled ({n} of {total})
- 1 Des 2026 · Hendra → 1 Dec 2026 · Hendra · 3 Okt 2026 · dibuka kembali Siti → 3 Oct 2026 · reopened by Siti
- Lanjutkan → Continue · Rekap → Summary
- Rows (sample): Desember 2026 → December 2026 (Draf, 46, Rp158.400.000 → Rp158,400,000) · November 2026 (46, Rp156.550.000) · Oktober 2026 → October 2026 (45, Rp154.900.000) · September 2026 (44, Rp151.300.000, dikoreksi) · Agustus 2026 → August 2026 (44, Rp150.800.000)

Components: Sidebar, Tombol Primer md, Tombol Hantu md, Lencana Kuning/Hijau/Biru, ikon/calendar, chevronRight, download, plus.
Phone: 10.7 (cards).

---

## 06.2 Gaji · periode draf / Payroll · draft period — `60:5864` (EN `84:7470`), 1280

Layout
```
Header breadcrumb: Gaji › Desember 2026
Toolbar 1: Lencana Kuning "Draf" · 13 --text-secondary status text · spacer ·
  Tombol Sekunder md ikon/repeat "Salin dari bulan lalu" · Tombol Sekunder md ikon/download "Unduh rekap" · Tombol Primer md ikon/send "Terbitkan slip"
Toolbar 2: search "Cari nama" · chip Lokasi: Semua · spacer · hint
Period table (8 rows drawn + total row); row 8 = unfilled state
```

Strings (ID → EN)
- Gaji → Payroll · Desember 2026 → December 2026 · Draf → Draft
- Diisi manual · belum terlihat karyawan → Filled in manually · not yet visible to employees
- Salin dari bulan lalu → Copy from last month · Unduh rekap → Download summary · Terbitkan slip → Publish payslips
- Cari nama → Search name · Lokasi: → Location: · Semua → All
- Catatan pendamping hanya informasi, tidak mengubah angka gaji → Reference notes are for information only and don't change pay
- Nama → Name · Gaji pokok → Base salary · Tunjangan → Allowances · Potongan → Deductions · Diterima → Take-home · Catatan pendamping → Reference notes
- Note patterns: {n} hadir · {n} telat · {n} alfa → {n} present · {n} late · {n} unexcused · {n} sakit → {n} sick · Lembur {n} j → Overtime {n} h · Reimburse Rp120.000 → Reimburse Rp120,000 · "–"
- Belum diisi → Not filled
- Total 46 karyawan · 1 belum diisi → Total 46 employees · 1 not filled
- Rows (sample): Dewi Lestari 4.500.000/600.000/200.000/4.900.000 · Rina Wulandari 4.000.000/500.000/150.000/4.350.000 · Budi Santoso 3.500.000/300.000/0/3.800.000 · Agus Pratama 3.000.000/200.000/50.000/3.150.000 · Fajar Nugroho 2.800.000/150.000/0/2.950.000 · Lukman Hakim 2.600.000/150.000/0/2.750.000 · Siti Aminah 3.200.000/250.000/100.000/3.350.000 · Maya Putri (Belum diisi)
- Totals (sample): 148.000.000 · 14.250.000 · 3.850.000 · 158.400.000

Rule: Diterima = Gaji pokok + Σ Tunjangan − Σ Potongan. Reference notes never change amounts.
Row click or ikon/more → 06.3 edit panel.

---

## 06.3 Gaji · ubah gaji karyawan / Payroll · edit pay — `60:6214` (EN `84:7684`), 1280

Layout: 06.2 underneath + scrim + right side panel.
```
Scrim full frame --scrim (Figma mis-positions it at x1180; build full-screen like 06.4)
Side panel 480 wide, full height, right edge, bg --bg-surface, border-left 1 --border-default, shadows 0 16 40 + 0 1 3
  Header h56 px20 gap10 border-bottom 1 --border-default: title T16M (fill) · ikon/x 18
  Body p20 column gap16
    Field "Gaji pokok" (label T13M, gap6): money input h38 radius --radius-md border 1 --border-default
      prefix box 39 wide "Rp" 14 --text-secondary, bg --bg-muted, border-right 1 --border-default; value 14
    Group "Tunjangan" (T13M, gap8): line rows gap8 center
      name input 224 · money input 170 (Rp prefix) · Tombol Hantu icon-only 29x38 ikon/trash 15
      Tombol (muted) h30 pl9 pr11 radius --radius-md bg --bg-muted border 1 --border-subtle ikon/plus "Tambah tunjangan" 14 --text-body
    Group "Potongan": same pattern, button "Tambah potongan"
    Take-home bar p12/14 radius --radius-md bg --bg-muted, space-between: T14M label · Mono 15 amount
    Reference notes box p12/14 gap6 radius --radius-md border 1 --border-default:
      T13M title · 3 lines 13 --text-body
  Footer h64 px20 gap8 justify end border-top 1 --border-default: Tombol Sekunder md "Batal" · Tombol Primer md ikon/check "Simpan"
```

Strings (ID → EN)
- Gaji Rina Wulandari · Desember 2026 → Rina Wulandari's pay · December 2026 (pattern "Gaji {nama} · {periode}")
- Gaji pokok → Base salary · Rp · 4.000.000 → 4,000,000 (sample)
- Tunjangan → Allowances · Uang makan → Meal allowance (sample) · Transport (sample) · 300.000 / 200.000 (sample)
- Tambah tunjangan → Add allowance
- Potongan → Deductions · BPJS Kesehatan → BPJS Health (sample, free-text name; no auto calc) · 150.000 (sample)
- Tambah potongan → Add deduction
- Diterima → Take-home · Rp4.350.000 → Rp4,350,000 (computed live)
- Catatan pendamping Desember → December reference notes
- 7 hadir · 1 terlambat · 0 tidak hadir · 0 alfa → 7 present · 1 late · 0 absent · 0 unexcused
- Lembur disetujui: 0 jam → Approved overtime: 0 hrs
- Reimburse belum dibayar: – → Unpaid reimbursements: –
- Batal → Cancel · Simpan → Save

Inputs: line name text, amount integer (digits only, formatted with thousands separator), remove line, add line. Placeholders not drawn.

---

## 06.4 Gaji · konfirmasi terbitkan / Payroll · confirm publish — `60:6514` (EN `84:7968`), 1280

Layout: 06.2 underneath + scrim + centered dialog.
```
Scrim full frame --scrim
Dialog 480 wide (h~314) centered (x400 y259), p20 gap16 radius 12 bg --bg-surface border 1 --border-default, shadows 0 16 40 + 0 1 3
  Header: column gap4 [T17M title; 13 --text-secondary subtitle] · ikon/x 18
  Body gap14:
    Summary box h62 radius --radius-md border 1 --border-default, 2 equal cells p12/14 gap4 (divider border-right 1 --border-default):
      label T12 --text-secondary · value Mono 16 --text-primary
    Warning box p10/12 gap8 radius --radius-md bg --status-yellow-bg: ikon/triangle 15 (--status-yellow-text) + 13/18 --status-yellow-text
    Checkbox row gap10: box 16x16 radius 4 bg --bg-inverse with ikon/check 11 (--icon-inverse) = checked · label 14
  Actions gap8 justify end: Tombol Sekunder md "Batal" · Tombol Primer md ikon/send "Terbitkan 45 slip"
```

Strings (ID → EN)
- Terbitkan slip Desember 2026? → Publish December 2026 payslips?
- Karyawan bisa langsung melihat dan mengunduh slipnya. → Employees can view and download their payslips right away.
- Karyawan → Employees · 46 (sample) · Total dibayarkan → Total paid out · Rp158.400.000 → Rp158,400,000 (sample)
- Gaji Maya Putri belum diisi. Slip Maya tidak diterbitkan sampai diisi. → Maya Putri's pay isn't filled in. Her payslip won't be published until it is. (shown only when ≥1 unfilled; list names)
- Kirim pemberitahuan ke karyawan → Notify employees (checkbox, default checked; in-app notification only)
- Batal → Cancel · Terbitkan 45 slip → Publish 45 payslips ({n} = filled rows)

---

## 06.5 Gaji · periode diterbitkan / Payroll · published period — `60:6764` (EN `84:8210`), 1280

Layout: like 06.2 with changes:
```
Header breadcrumb: Gaji › November 2026
Toolbar 1: Lencana Hijau "Diterbitkan" · 13 --text-secondary · spacer ·
  Tombol Sekunder md ikon/download "Unduh rekap" · Tombol Sekunder md ikon/unlock "Buka kembali untuk koreksi"
Toolbar 2: same as 06.2
Table: notes column 266 + action column 70: "Slip" T13M + ikon/chevronRight 14 (opens 06.6). No ikon/more (read-only).
Total row label "Total 46 karyawan" (no unfilled count)
```

Strings (ID → EN)
- November 2026 · Diterbitkan → Published
- Diterbitkan 1 Des 2026 oleh Hendra · 46 slip terkirim → Published 1 Dec 2026 by Hendra · 46 payslips sent
- Unduh rekap → Download summary · Buka kembali untuk koreksi → Reopen to correct
- Slip → Payslips (EN page; per-row link, should be "Payslip")
- Total 46 karyawan → Total 46 employees
- Notes (sample, full month): 22 hadir · 0 telat · 0 alfa → 22 present · 0 late · 0 unexcused; 21 hadir · 2 telat; 19 hadir · 6 telat · 1 alfa; 20 hadir · 5 telat; 20 hadir · 1 telat (Maya Putri 3.100.000/250.000/0/3.350.000)
- Other strings as 06.2.

Rule: reopening creates a correction (period later shows "Diterbitkan · dikoreksi", Lencana Biru) and is logged in the activity log.

---

## 06.6 Gaji · pratinjau slip / Payroll · payslip preview — `60:7099` (EN `84:8429`), 1280

Layout: 06.5 underneath + scrim + dialog 520 wide (h~645, x380 y94), same dialog style as 06.4.
```
Header: T17M title · 13 --text-secondary subtitle · ikon/x 18
Slip panel p20 gap14 radius --radius-lg border 1 --border-default:
  Business row gap10: logo 32x32 radius --radius-md bg --accent-brand, initials T12M --on-brand · column [T14M name; T12 --text-secondary]
  KV rows (label col 110, 14 --text-secondary): Nama / Jabatan
  Divider 1 --border-subtle
  Section label T13M "Pendapatan"
  Line rows space-between: label 14 --text-body · amount Mono 13 --text-primary
  Subtotal row pt6 border-top 1 --border-subtle: T14M label · Mono 13
  Section label T13M "Potongan" · lines · subtotal
  Take-home bar p12/14 radius --radius-md bg --bg-muted: T14M label · Mono 15 amount
Actions justify end: Tombol Primer md ikon/download "Unduh PDF"
```

Strings (ID → EN)
- Slip gaji Rina Wulandari → Rina Wulandari's payslip
- November 2026 · diterbitkan 1 Des 2026 → November 2026 · published 1 Dec 2026
- Toko Maju Jaya (sample business) · TM · Slip gaji · November 2026 → Payslip · November 2026
- Nama → Name · Rina Wulandari (sample) · Jabatan → Position · Kasir · Toko Pusat → Cashier · Main Store (sample)
- Pendapatan → Earnings · Gaji pokok → Base salary · Uang makan → Meal allowance · Transport (sample lines) · Total pendapatan → Total earnings
- Potongan → Deductions · BPJS Kesehatan → BPJS Health (sample) · Total potongan → Total deductions
- Jumlah diterima → Take-home pay · Rp4.350.000 → Rp4,350,000
- Amounts (sample): 4.000.000 · 300.000 · 200.000 · 4.500.000 · 150.000 · 150.000
- Unduh PDF → Download PDF

Note: reference notes are NOT printed on the slip. PDF is generated server-side (no third party).

---

## Shared phone pieces (09.x)

See `05-requests.md` "Shared phone pieces": status bar h44, header h52, content p16 gap12, Tab Bar Karyawan h78 (here active = "Slip"/"Payslips", ikon/wallet).

## 09.24 Slip · daftar / Payslips · list — `67:8881` (EN `84:10970`), 390

Layout
```
Header (tab style): "Slip gaji" T20M + bell
Content p16 gap12:
  List card (radius --radius-lg border 1 --border-default, no padding)
    Row h60 px14 gap10 center, border-bottom 1 --border-subtle (none on last)
      newest unread row: bg --bg-subtle + 7x7 dot --chart-line after month (= new)
      icon tile 32x32 radius --radius-md bg --bg-muted, ikon/wallet 15 (--icon-primary)
      column gap2 (fill): T14M month · T12 --text-secondary published date
      amount Mono 13 --text-primary · ikon/chevronRight 14 (--icon-secondary)
  Footnote 13 --text-secondary
Tab Bar active Slip
```

Strings (ID → EN)
- Slip gaji → Payslips
- Terbit 1 Des → Published 1 Dec · Terbit 1 Nov → Published 1 Nov · Terbit 1 Sep → Published 1 Sep · Terbit 1 Agu → Published 1 Aug
- Terbit 1 Okt · dikoreksi 3 Okt → 1 Oct · corrected 3 Oct (EN page drops "Published"; use "Published 1 Oct · corrected 3 Oct")
- Months (sample): November 2026 · Oktober 2026 → October 2026 · September 2026 · Agustus 2026 → August 2026 · Juli 2026 → July 2026
- Amounts (sample): Rp4.350.000 → Rp4,350,000 · Rp4.200.000 → Rp4,200,000
- Slip Desember terbit setelah Admin menerbitkan periode gaji. → December's payslip appears once your Admin publishes the pay period. ({bulan} = current unpublished month)

States: list (this), empty 09.26. Row tap → 09.25.

---

## 09.25 Slip · detail / Payslips · detail — `67:8986` (EN `84:11028`), 390

Layout (no tab bar)
```
Header: ikon/arrowLeft 20 + title T17M
Content p16 gap12:
  Summary card p16 gap6:
    Business row gap10: logo 28x28 radius 7 bg --accent-brand, initials T10M --on-brand · column [T13M business; T12 --text-secondary "name · position"]
    spacer 6
    label 13 --text-secondary · amount Inter 30 Medium --text-primary (not mono here)
  Earnings card (no padding):
    Section head h36 px14 bg --bg-muted border-bottom 1 --border-default: T13M
    Line rows h38 px14 space-between, border-bottom 1 --border-subtle: label 14 --text-body · Mono 13
    Total row h40 px14: T14M label · Mono 13
  Deductions card: same pattern
  spacer
  Tombol Sekunder HP full "Unduh PDF"
```

Strings (ID → EN)
- Slip November 2026 → November 2026 payslip (pattern "Slip {periode}" → "{period} payslip")
- Toko Maju Jaya · TM (sample) · Rina Wulandari · Kasir → Rina Wulandari · Cashier (sample)
- Jumlah diterima → Take-home pay · Rp4.350.000 → Rp4,350,000
- Pendapatan → Earnings · Gaji pokok → Base salary · Uang makan → Meal allowance · Transport · Total pendapatan → Total earnings
- Potongan → Deductions · BPJS Kesehatan → BPJS Health · Total potongan → Total deductions
- Amounts (sample): 4.000.000 · 300.000 · 200.000 · 4.500.000 · 150.000 · 150.000
- Unduh PDF → Download PDF

---

## 09.26 Slip · kosong / Payslips · empty — `67:9032` (EN `84:11071`), 390

Layout: tab header "Slip gaji" + bell; content = centered empty state (column gap10): icon tile 48x48 radius 14 bg --bg-muted, ikon/wallet 22 (--icon-secondary) · T16M title · 14 --text-secondary centered body, width 280. Tab Bar active Slip.

Strings (ID → EN)
- Slip gaji → Payslips
- Belum ada slip gaji → No payslips yet
- Slip muncul di sini setelah Admin menerbitkan gaji. Kamu akan mendapat pemberitahuan. → Payslips appear here once your Admin publishes payroll. You'll be notified.
