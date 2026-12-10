# 08 Pengaturan / Settings (laptop 08.1–08.9)

Source: Figma `JNdFjAreICfOeiLakvgKcE`, page Trackly (ID) with strings from Trackly EN.
Notation: sizes in px; colors are token names from `docs/design/tokens.css`. Default text = Inter 14/20 Regular `--text-primary`.
"T13M" = Inter 13 Medium. Mono = Space Mono Regular.

## Shared settings shell (every 08.x)

```
Frame 1280x832, bg --bg-surface, row
  Sidebar 220 (component, active = "Pengaturan"/"Settings", ikon/settings)
  Main (fill) column
    Header h50, px20, gap8, border-bottom 1 --border-default: "Pengaturan" T18M · spacer · bell button 32 (ikon/bell 18 + 7px dot --status-red-text)
    Body row (fill)
      Settings sub-nav 230 wide, pt16 pb16 px12, column gap2, border-right 1 --border-default
        Item h32, px8, gap9, radius --radius-sm (6), icon 16 + label
          active: bg --sidebar-active, label 14 Medium --text-primary (no left marker)
          inactive: no bg, label 14 Regular --text-body
      Content (fill) pt24 pb24 px32, column gap18
        Page title row (gap10, align center): [title Inter 20 Medium --text-primary / subtitle 14 --text-secondary, gap4] · right: action button
```

Sub-nav items (icon · ID → EN), route order:
1. ikon/building · Profil usaha → Business profile
2. ikon/mapPin · Lokasi → Location
3. ikon/clock · Jam kerja → Work hours
4. ikon/camera · Aturan absen → Attendance rules
5. ikon/sun · Cuti & reimbursement → Leave & reimbursement
6. ikon/shield · Admin → Admin
7. ikon/history · Log aktivitas → Activity log
8. ikon/database · Cadangan & pembaruan → Backup & updates

Shared pieces
- Text input: h38, pl11 pr10, gap8, radius --radius-md, bg --bg-surface, border 1 --border-default, value 14 --text-primary; label T13M above (gap6); hint 12 --text-secondary below.
- Number input with unit: same box; value 14 --text-primary + unit 14 --text-secondary right after it (e.g. "10 menit").
- Toggle (Sakelar) 34x20, radius 10: on = bg --action-primary-bg, knob 16 at x16; off = bg --bg-active, knob at x2; knob bg --bg-surface + --shadow-xs.
- Radio 16 circle: off = border 1 --border-default; on = border 5 --icon-primary on --bg-surface.
- Settings card: radius --radius-lg (10), border 1 --border-default, bg --bg-surface. Card header h48, px16, gap8, border-bottom 1 --border-subtle: icon 16 + title Inter 15 Medium. Setting row p14/16, gap16, border-bottom 1 --border-subtle (last none): [title T14M / desc 13 --text-secondary, gap2] · control.
- Note box: p10/12, gap8, radius --radius-md, bg --bg-subtle, border 1 --border-subtle, ikon/info 15 + 13 --text-body.
- Save button: Tombol Primer md, ikon/check, "Simpan" → "Save".

---

## 08.1 Pengaturan · profil usaha / Settings · business profile — `61:6917` (EN `84:8939`), 1280

```
Title "Profil usaha" + subtitle · Tombol Primer md "Simpan" (ikon/check)
Form 560 wide, column gap16
  Nama usaha: text input
  Logo: upload row p12, gap12, radius --radius-lg, border 1 --border-default
    logo tile 48x48 radius 10 bg --accent-brand, initials 14 Medium --on-brand
    [filename 14 / hint 12 --text-secondary] (fill)
    Tombol Sekunder md "Ganti" (ikon/upload) · Tombol Hantu icon-only ikon/trash (29x32)
  Zona waktu: select (input + ikon/chevronDown right)
  Alamat aplikasi: read-only input, bg --bg-muted, ikon/lock left + hint below
```
Strings (ID → EN)
- Profil usaha → Business profile
- Nama dan logo tampil di aplikasi dan slip gaji. → Name and logo appear in the app and on payslips.
- Simpan → Save · Nama usaha → Business name · Logo → Logo
- PNG atau JPG, maks. 2 MB → PNG or JPG, max 2 MB · Ganti → Replace
- Zona waktu → Time zone · WIB · Jakarta (GMT+7) (same in EN; options WIB/WITA/WIT)
- Alamat aplikasi → App address
- Diatur saat pemasangan. Harus HTTPS supaya kamera dan GPS di HP berfungsi. → Set during installation. Must be HTTPS so phone camera and GPS work.
- Sample: Toko Maju Jaya, TM, logo-toko-maju.png, hris.tokomajujaya.id (sample)

---

## 08.2 Pengaturan · lokasi / Settings · locations — `61:7132` (EN `84:9015`), 1280

```
Title "Lokasi" + subtitle · Tombol Primer md "Tambah lokasi" (ikon/plus)
Location grid: row gap16, 2 cards each 375 (fill/2)
  Card radius --radius-lg, border 1 --border-default, column
    Map preview h170 ("Peta" component): bg --bg-subtle, road lines --border-default,
      radius ellipse fill --chart-fill + 1px dashed --chart-line, pin ikon/mapPin stroke --chart-line, centered
    Info p14/16, column gap8
      Top row: name Inter 16 Medium (fill) · Tombol Sekunder sm (h28) "Ubah" (ikon/edit)
      Address 13 --text-secondary
      Meta row gap14: [ikon/circleDash + "Radius 100 m"] [ikon/users + "28 karyawan"], 13 --text-body, icon gap6
Note box (full width)
```
Strings (ID → EN)
- Lokasi → Location
- Setiap karyawan terdaftar di satu lokasi. Absen dibandingkan dengan titik dan radius lokasinya. → Each employee belongs to one location. Clock-ins are checked against its point and radius.
- Tambah lokasi → Add location · Ubah → Edit
- Radius {n} m → {n} m radius · {n} karyawan → {n} employees
- Pilihan cabang (filter lokasi, kolom lokasi) baru muncul di layar setelah ada lokasi kedua. → Branch options (location filter, location column) only appear once there's a second location.
- Sample: Toko Pusat → Main Store, "Jl. Raya Bekasi No. 12, Bekasi Timur" → "Jl. Raya Bekasi No. 12, East Bekasi", 28; Cabang Timur → East Branch, "Jl. Raya Kalimalang No. 45, Bekasi" (same), 18

Map: static/illustrative in Figma. Use a lightweight map (no third-party key) or the same stylized placeholder.

---

## 08.3 Pengaturan · tambah lokasi / Settings · add location — `61:7400` (EN `84:9097`), 1280

Underlay: 08.2. Scrim full frame --scrim.
```
Dialog 560 wide, top 40, centered horizontally, p20, column gap16, radius 12 (--radius-card), bg --bg-surface, border 1 --border-default, 2 shadows
  Header: title Inter 17 Medium (fill) · ikon/x 18 (close)
  Body column gap14
    Nama lokasi: text input
    Alamat: input with ikon/search left (address search)
    Map h220, radius --radius-lg, border 1 --border-default (Peta: radius circle + pin, draggable pin implied)
    Radius absen: number input 240 wide, unit "meter"; hint 12 --text-secondary
  Footer row gap8, justify end: Tombol Sekunder md "Batal" · Tombol Primer md "Simpan lokasi" (ikon/check)
```
Strings (ID → EN)
- Tambah lokasi → Add location
- Nama lokasi → Location name · Alamat → Address
- Radius absen → Clock-in radius · meter → meters
- Batal → Cancel · Simpan lokasi → Save location
- Sample: Gudang Cikarang → Cikarang Warehouse; "Jl. Industri Selatan 3, Cikarang"; 150; hint "Gudang lebih luas, jadi radius dibuat 150 m." → "The warehouse is bigger, so the radius is 150 m." (sample hint; real hint text is free/explanatory)

Inputs: name text; address search text; radius number (meters, default 100 per 08.2).

---

## 08.4 Pengaturan · jam kerja / Settings · work hours — `61:7532` (EN `84:9212`), 1280

```
Title "Jam kerja" + subtitle · Tombol Primer md "Simpan"
Day table 620 wide, radius --radius-lg, border 1 --border-default, column
  Day row h54, px16, gap12, align center, border-bottom 1 --border-subtle (last none)
    Toggle · day name 100w T14M · time input 100w (ikon/clock left, "08.00") · "–" --text-secondary · time input 100w
    Off day: toggle off, day name 14 Regular --text-secondary, then "Libur" 14 --text-secondary instead of inputs
Note box 620 wide
```
Strings (ID → EN)
- Jam kerja → Work hours
- Acuan terlambat untuk karyawan yang tidak punya shift di hari itu. → Used to flag lateness for employees without a shift that day.
- Senin/Selasa/Rabu/Kamis/Jumat/Sabtu/Minggu → Monday/Tuesday/Wednesday/Thursday/Friday/Saturday/Sunday
- Libur → Off
- Time format: ID "08.00" → EN "08:00"
- Karyawan yang punya shift memakai jam shift. Atur shift di Kehadiran › Jadwal shift. → Employees with a shift use the shift hours. Set shifts in Attendance › Shift schedule.
- Sample defaults: Mon–Fri 08.00–17.00, Sat 08.00–15.00, Sun off.

---

## 08.5 Pengaturan · aturan absen / Settings · attendance rules — `62:7504` (EN `84:9351`), 1280

```
Title "Aturan absen" + subtitle · Tombol Primer md "Simpan"
Card 1 (720 wide), 4 setting rows
  Wajib selfie → toggle (on)
  Validasi lokasi → toggle (on)
  Toleransi terlambat → number input 130w "10" + "menit"
  Batas akurasi GPS → number input 130w "100" + "meter"
Card 2 (720) header ikon/camera "Penyimpanan foto absen"
  Body p14/16 (pb14), column gap10: 3 radio rows (gap10): radio · label 14 · hint 13 --text-secondary
    default selected = 90 days
  Footer row (pt10, border-top 1 --border-subtle, gap10): stats 13 --text-secondary · Tombol Sekunder (h30) danger-text "Hapus foto sebelum 1 Sep 2026" (ikon/trash, label --status-red-text)
```
Strings (ID → EN)
- Aturan absen → Attendance rules
- Berlaku untuk semua lokasi. Radius diatur per lokasi. → Applies to all locations. Radius is set per location.
- Wajib selfie → Require selfie / Kamera depan terbuka saat absen. Foto tidak bisa diambil dari galeri. → The front camera opens when clocking in. Photos can't be picked from the gallery.
- Validasi lokasi → Location check / Absen di luar radius tetap tercatat dan ditandai “di luar lokasi”. → Clock-ins outside the radius are still recorded and marked “off-site”.
- Toleransi terlambat → Late grace period / Absen masuk lewat jam masuk + toleransi dihitung terlambat. → Clock-ins after start time + grace period count as late. / menit → min
- Batas akurasi GPS → GPS accuracy limit / Lebih buruk dari batas ini ditandai “lokasi kurang akurat”. → Anything worse than this is marked “low location accuracy”. / meter → meters
- Penyimpanan foto absen → Clock-in photo storage
- Hapus otomatis setelah 30 hari → Auto-delete after 30 days · Hemat ruang server → Saves server space
- Hapus otomatis setelah 90 hari → Auto-delete after 90 days · Bawaan → Default
- Jangan pernah dihapus → Never delete · Ruang server bisa cepat penuh → Server space can fill up quickly
- {n} foto · {size} tersimpan → {n} photos · {size} stored (sample "2.318 foto · 1,2 GB" → "2,318 photos · 1.2 GB")
- Hapus foto sebelum {date} → Delete photos before {date} (sample 1 Sep 2026; should open a confirm dialog — not drawn)

Defaults: selfie on, location check on, grace 10 min, GPS accuracy 100 m, retention 90 days.

---

## 08.6 Pengaturan · cuti & reimbursement / Settings · leave & reimbursement — `62:7735` (EN `84:9447`), 1280

No Save button in the title row (changes apply per row).
```
Title "Cuti & reimbursement" + subtitle
Two columns row gap16 (each 375, top aligned)
  Card A header ikon/sun "Jenis cuti & izin" · spacer · Tombol Sekunder sm (h28) "Tambah" (ikon/plus)
    Type row h52, px16, gap10, border-bottom --border-subtle: [name T14M / origin 12 --text-secondary] (fill) · "Potong jatah" 13 --text-secondary · toggle
    Footer row p12/16, bg --bg-subtle, border-top 1 --border-subtle: "Jatah cuti bawaan" 14 (fill) · number input 110w "12" + "hari"
  Card B header ikon/receipt "Kategori reimbursement" · Tombol Sekunder sm "Tambah"
    Category row h52, px16, gap10: [name T14M / origin 12 --text-secondary] (fill) · Tombol Hantu icon-only ikon/edit (29x28)
```
Strings (ID → EN)
- Cuti & reimbursement → Leave & reimbursement
- Jenis yang muncul saat karyawan membuat pengajuan dari HP. → Types shown when employees make a request from their phone.
- Jenis cuti & izin → Leave & time-off types · Kategori reimbursement → Reimbursement categories · Tambah → Add
- Potong jatah → Deducts allowance · Bawaan → Default · Ditambah {admin} → Added by {admin}
- Cuti tahunan → Annual leave (deducts: on) · Sakit → Sick (off) · Izin → Personal leave (off) · Cuti menikah → Wedding leave (off, sample custom type, "Ditambah Hendra")
- Jatah cuti bawaan → Default leave allowance · hari → days (default 12)
- Transportasi → Transport · Makan → Meals · Lainnya → More (EN page says "More"; "Other" reads better — confirm) · Bahan bakar → Fuel (sample custom, "Ditambah Siti" → "Added by Siti")

Toggle in leave rows = "Potong jatah" (deducts from leave balance), not enable/disable.

---

## 08.7 Pengaturan · admin / Settings · admins — `62:8004` (EN `84:9563`), 1280

```
Title "Admin" + subtitle · Tombol Primer md "Jadikan Admin" (ikon/shield)
Card 720 wide containing table
  Head h38, px20, gap16, border-bottom --border-subtle, labels 14 --text-secondary
  Columns: Nama 250 | Peran 150 | Sejak 120 | actions 110 (right aligned)
  Row h60, px20, gap16
    Nama: avatar 24 circle (initials Inter 9 Medium --text-body; bg --bg-active or --tint-green) + [name 14 / sub 12 --text-secondary]
    Peran: Lencana Abu (gray dot 7x7 radius 2 --icon-secondary + 13 --text-body)
    Sejak: date 14 --text-body
    actions: first admin "–" 14 --text-tertiary; others Tombol Sekunder sm (h28) "Cabut" (ikon/userX, label --status-red-text)
Note box 720 wide
```
Strings (ID → EN)
- Admin → Admin
- Admin bisa mengelola semua data usaha. Persetujuan pengajuan hanya satu tingkat. → Admins can manage all business data. Requests need just one approval.
- Jadikan Admin → Make Admin
- Nama → Name · Peran → Role · Sejak → Since
- Pemilik · juga tercatat sebagai karyawan → Owner · also listed as an employee
- Admin pertama → First Admin · Admin → Admin (badges)
- Admin toko · Cabang Timur → Store admin · East Branch (sample sub-line: job title · location)
- Cabut → Revoke
- Admin pertama tidak bisa dicabut. Setiap pemberian dan pencabutan peran tercatat di log aktivitas. → The first Admin can't be revoked. Every role grant and revoke is recorded in the activity log.
- Sample: Hendra Wijaya (HW) 3 Mar 2021; Siti Aminah (SA) "1 Agu 2023" → "1 Aug 2023"

"Jadikan Admin" opens an employee picker (not drawn). Revoke should confirm (not drawn).

---

## 08.8 Pengaturan · log aktivitas / Settings · activity log — `62:8231` (EN `84:9649`), 1280

Read-only (append-only log; no edit/delete affordances).
```
Title "Log aktivitas" + subtitle (no action button)
Filter row h28, gap6: 3 filter chips · spacer · count 13 --text-secondary
  Chip h28, pl8 pr9, gap6, radius 7, bg --bg-muted, border 1 --border-subtle, icon 14 + label 14 --text-body
  Date chip: "Tanggal:" 14 --text-body + value 14 Medium --text-primary
Card 766 (full) with table
  Head h38, px16, gap16. Columns: Waktu 110 | Pelaku 160 | Aksi 170 | Rincian (fill, 244)
  Row h56, px16, gap16, border-bottom --border-subtle
    Waktu: Space Mono 13 --text-secondary ("10 Des 08.40")
    Pelaku: avatar 22 (initials 9 Medium) + name 14
    Aksi: icon 16 + 14 --text-body
    Rincian: [subject 14 --text-primary / detail 12 --text-secondary]
```
Strings (ID → EN)
- Log aktivitas → Activity log
- Siapa mengubah apa dan kapan. Catatan tidak bisa diubah atau dihapus. → Who changed what, and when. Entries can't be edited or deleted.
- Jenis aksi → Action type (ikon/layers) · Pelaku → By (ikon/user) · Tanggal: → Date: (ikon/calendar) · 1–10 Des → 1–10 Dec
- {n} catatan → {n} entries (sample 128)
- Waktu → Time · Pelaku → By · Aksi → Action · Rincian → Details
- Action labels (icon): Koreksi absen → Correct attendance (edit) · Tandai alfa → Mark unexcused (flag) · Ubah pengaturan → Change setting (settings) · Tolak pengajuan → Reject request (x) · Terbitkan SP → Issue warning (flag) · Terbitkan gaji → Publish payroll (send) · Ubah data karyawan → Edit employee (userPlus)
- Sample details (sample):
  - Absen pulang Lukman Hakim, 9 Des → Lukman Hakim clock-out, 9 Dec / Ditambah 17.10 · lupa absen pulang → Added 17:10 · forgot to clock out
  - Bayu Firmansyah, 8 Des → Bayu Firmansyah, 8 Dec / Tidak hadir tanpa kabar → Absent without notice
  - Toleransi terlambat → Late grace period / 5 menit menjadi 10 menit → 5 min to 10 min
  - Lembur Fajar Nugroho, 5 Des → Fajar Nugroho overtime, 5 Dec / Tidak ada tugas lembur → No overtime assigned
  - SP1 Agus Pratama → Warning 1 Agus Pratama / Berlaku sampai 3 Jun 2027 (EN page left untranslated; use "Valid until 3 Jun 2027")
  - Periode November 2026 → November 2026 period / 46 slip diterbitkan → 46 payslips published
  - Bayu Firmansyah / Status kerja Magang → Kontrak → Employment type Intern → Contract
- Time format: ID "10 Des 08.40" → EN "10 Dec 08:40"

---

## 08.9 Pengaturan · cadangan & pembaruan / Settings · backup & updates — `62:8548` (EN `84:9812`), 1280

```
Title "Cadangan & pembaruan" + subtitle (no action button)
Card 1 (720) header ikon/database "Cadangan data"
  Row: Cadangan otomatis harian → toggle (on)
  Row: Unduh cadangan → Tombol Sekunder md "Unduh cadangan" (ikon/download)
Card 2 (720) header ikon/refresh "Versi aplikasi"
  Body p14/16 pb16, column gap12
    Version row gap10: "Terpasang" 14 --text-secondary · "v1.4.2" Space Mono 13 --text-primary · spacer · Lencana Biru "Versi 1.5.0 tersedia"
    Note box (release notes) ikon/info
    Tombol Sekunder md "Buka panduan pembaruan" (ikon/arrowRight)
```
Strings (ID → EN)
- Cadangan & pembaruan → Backup & updates
- Data hanya ada di server usaha. Simpan cadangan di tempat lain secara berkala. → Data lives only on your business server. Keep a backup somewhere else regularly.
- Cadangan data → Data backup
- Cadangan otomatis harian → Daily automatic backup
- Terakhir: hari ini 02.00 · 48 MB · 7 cadangan terakhir disimpan di server → Last: today 02:00 · 48 MB · last 7 backups kept on the server (time/size sample)
- Unduh cadangan → Download backup
- Simpan file cadangan ke laptop atau Google Drive minimal sebulan sekali. → Save a backup file to a laptop or Google Drive at least once a month.
- Versi aplikasi → App version · Terpasang → Installed · Versi {v} tersedia → Version {v} available (Lencana Biru)
- Release note sample: "v1.5.0: perbaikan absen di HP Android 14 dan rekap bulanan lebih cepat. Ikuti panduan pembaruan, lalu muat ulang halaman." → "v1.5.0: fixes clock-in on Android 14 phones and speeds up the monthly summary. Follow the update guide, then reload the page."
- Buka panduan pembaruan → Open update guide

States: when up to date, hide the badge + note (not drawn).
