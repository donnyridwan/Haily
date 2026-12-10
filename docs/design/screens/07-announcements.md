# 07 Pengumuman / Announcements (laptop 07.1–07.3) + HP Karyawan 09.27–09.29

Source: Figma `JNdFjAreICfOeiLakvgKcE`, page Trackly (ID) with strings from Trackly EN.
Notation: sizes in px; colors are token names from `docs/design/tokens.css` (`--text-secondary` etc.).
Default text = Inter 14/20 Regular `--text-primary`. "T13M" = Inter 13 Medium. Mono = Space Mono.

## Shared laptop shell (all 07.x and 08.x)

```
Frame 1280x832, bg --bg-surface, row
  Sidebar 220 (component, active item = "Pengumuman"/"Announcements", ikon/megaphone)
  Main (fill) column
    Header h50, px20, gap8, align center, border-bottom 1 --border-default
      Title T18M --text-primary
      Count chip (optional): px6 py2, radius 5, bg --bg-muted, border 1 --border-subtle, T11M --text-body
      spacer
      Notification button 32x32 radius --radius-md: ikon/bell 18 + red dot 7x7 (--status-red-text) at x19,y6
    Toolbar h56, px20, gap8, align center, border-bottom 1 --border-default
      helper text 14 --text-body · spacer · primary action button
```

---

## 07.1 Pengumuman · daftar / Announcements · list — `61:6429` (EN `84:8701`), 1280

Layout
```
Shell (count chip "4")
Toolbar: helper text · Tombol Primer md "Tulis pengumuman" (ikon/edit 15, pl9 pr11, gap6, shadow --shadow-xs)
Table (full width, no outer card)
  Head row h38, px20, gap16, border-bottom 1 --border-subtle, labels 14 --text-secondary
  Columns: Judul (fill) | Ditujukan 150 | Dibaca 160 | Diterbitkan 170 | actions 16
  Body row h60, px20, gap16, align center, border-bottom 1 --border-subtle
    Judul: 2 lines — title 14 --text-primary; preview 12/16 --text-secondary, single line ellipsis
    Ditujukan: icon 14 (ikon/users = all, ikon/building = one location) gap8 + 14 --text-body
    Dibaca: "31 dari 46" 14 --text-body
    Diterbitkan: "<when> · <admin first name>" 14 --text-secondary
    actions: ikon/more 16 (row menu)
```

Strings (ID → EN)
- Pengumuman → Announcements (title, sidebar)
- Pengumuman tampil di beranda HP karyawan → Announcements appear on the employee app home screen
- Tulis pengumuman → Write announcement
- Judul → Title · Ditujukan → Audience · Dibaca → Read · Diterbitkan → Published
- Semua karyawan → All employees
- {n} dari {total} → {n} of {total}
- Hari ini, 07.40 · Hendra → Today, 07:40 · Hendra (relative date + time, ID uses "." EN uses ":")
- Kemarin · Siti → Yesterday · Siti · 2 Des · Hendra → 2 Dec · Hendra
- Sample rows (sample):
  - Libur Natal & tahun baru → Christmas & New Year holiday / "Toko tutup 25 Des dan 1 Jan. Shift 24 dan 31 Des pulang 15.00." → "Store closed 25 Dec and 1 Jan. Shifts on 24 and 31 Dec end at 15:00." / Semua karyawan / 31 dari 46
  - Stok opname Sabtu → Stocktake on Saturday / "Semua staf gudang masuk 07.00. Lembur dihitung dari jam pulang." → "All warehouse staff start at 07:00. Overtime counts from end time." / Toko Pusat → Main Store / 26 dari 28
  - Seragam baru → New uniforms / "Ambil seragam di Cabang Timur, ukuran sudah disiapkan." → "Pick up uniforms at East Branch, sizes are ready." / Cabang Timur → East Branch / 18 dari 18
  - Slip November sudah terbit → November payslips are out / "Cek di menu Slip. Hubungi Admin kalau ada yang tidak sesuai." → "Check the Payslips menu. Contact your Admin if anything looks wrong." / Semua karyawan / 44 dari 46

Components: Sidebar, Tombol Primer md (icon left), ikon/edit, ikon/users, ikon/building, ikon/more, ikon/bell.
States: list (this), empty = 07.3, write panel = 07.2. Phone: rows become cards (see 09.27 pattern).

---

## 07.2 Pengumuman · tulis / Announcements · write — `61:6654` (EN `84:8786`), 1280

Layout: 07.1 underneath + scrim + right side panel (sheet).
```
Scrim full frame, --scrim (Figma uses 24% opacity here vs 32% in the token; use the token)
Side panel 520 wide, full height, right-aligned, bg --bg-surface, border-left 1 --border-default, 2 drop shadows, column
  Panel header h56, px20, gap10, border-bottom 1 --border-default
    title T16M --text-primary (16px, not a token size) · ikon/x 18 (close)
  Panel body (fill) p20, column gap16
    Field "Judul": label T13M (gap6) → input h38, pl11 pr10, radius --radius-md, bg --bg-surface, border 1 --border-default, 14 text
    Field "Isi": label T13M → textarea h88, pt10 pl11 pr10, same style
    Field "Ditujukan ke" (label T13M, gap8) → 2 radio cards, gap8
      Radio card h42, p10/12, gap10, radius --radius-md, border 1 --border-default
        selected: border 1 --icon-primary; radio 16 circle with 5px --icon-primary ring (border 5) on --bg-surface
        unselected: radio 16 circle border 1 --border-default
        label 14 --text-primary (fill) · right meta 13 --text-secondary
    Field "Lampiran (opsional)": label T13M + "(opsional)" 13 Regular --text-secondary, gap4
      → file box h38 like input: ikon/paperclip 15 + filename 14
    Note box p10/12, gap8, radius --radius-md, bg --bg-subtle, border 1 --border-subtle: ikon/info 15 + 13 --text-body
  Panel footer h64, px20, gap8, justify end, border-top 1 --border-default
    Tombol Sekunder md "Batal" · Tombol Primer md "Terbitkan" (ikon/send 15)
```

Strings (ID → EN)
- Tulis pengumuman → Write announcement (panel title)
- Judul → Title · Isi → Body · Ditujukan ke → Send to
- Semua karyawan → All employees · {n} orang → {n} people (sample 46)
- Satu lokasi → One location · Pilih lokasi → Choose location (select trigger text, right side)
- Lampiran → Attachment · (opsional) → (optional)
- Karyawan melihat pengumuman di beranda HP dengan tanda belum dibaca. → Employees see the announcement on their app home screen with an unread badge.
- Batal → Cancel · Terbitkan → Publish
- Sample values: title "Libur Natal & tahun baru" → "Christmas & New Year holiday"; body "Toko tutup 25 Desember dan 1 Januari. Shift 24 dan 31 Desember pulang lebih awal pukul 15.00. Selamat berlibur!" → "The store is closed on 25 December and 1 January. Shifts on 24 and 31 December end early at 15:00. Happy holidays!"; file "jadwal-libur.pdf" → "holiday-schedule.pdf" (sample)

Inputs: Judul text (required); Isi textarea (multi-line); Ditujukan radio group default "Semua karyawan", "Satu lokasi" reveals/uses a location picker ("Pilih lokasi"); Lampiran single file (optional), shown as filled filename row.
Components: side panel (sheet) pattern, Tombol Sekunder md, Tombol Primer md, ikon/x, ikon/paperclip, ikon/info, ikon/send.

---

## 07.3 Pengumuman · kosong / Announcements · empty — `61:6789` (EN `84:8913`), 1280

Layout
```
Shell (no count chip) + toolbar same as 07.1 (helper text + Tombol Primer "Tulis pengumuman")
Empty state: fills rest, column gap12, centered both axes, pb80
  Icon tile 52x52 radius 14, bg --bg-muted, ikon/megaphone 24
  Title T17M --text-primary (17px)
  Text block 380 wide, 14/20 --text-secondary, centered (2 lines)
  Tombol Primer md "Tulis pengumuman" (ikon/edit)
```

Strings (ID → EN)
- Belum ada pengumuman → No announcements yet
- Tulis info libur, jadwal khusus, atau aturan baru. Bisa untuk semua karyawan atau satu lokasi. → Share holidays, special schedules or new rules. Send to all employees or one location.
- Tulis pengumuman → Write announcement

---

## 09.27 Pengumuman · daftar (HP karyawan) / Announcements · list — `67:9082` (EN `84:11087`), 390

Layout (no tab bar on this screen; it is a pushed page)
```
Frame 390x844, bg --bg-surface, column
  Status bar h44, px28: time "09.41" T14M (device chrome, sample)
  Page header h52, px16, gap10, border-bottom 1 --border-default: ikon/arrowLeft (back) + title T17M
  Body p16, column gap12
    List card radius --radius-lg (10), border 1 --border-default, bg --bg-surface, column, no gap
      Item p12/14, column gap4, border-bottom 1 --border-subtle (last: none)
        unread item: bg --bg-subtle; title T14M; 7x7 dot radius 4 bg --chart-line before title
        read item: bg none; title 14 Regular
        Top row gap6: [dot] title (fill) · time 12 --text-secondary
        Preview 13/18 --text-body (wraps, ~2 lines)
        Audience row gap5: icon (ikon/users | ikon/building) + 12 --text-secondary
```

Strings (ID → EN)
- Pengumuman → Announcements
- 2 jam → 2 hrs · Kemarin → Yesterday · 1 Des → 1 Dec (relative time)
- Semua karyawan → All employees · Toko Pusat → Main Store (sample location)
- Sample items (sample): Libur Natal & tahun baru → Christmas & New Year holiday (unread) / Stok opname Sabtu → Stocktake on Saturday, "Staf gudang masuk 07.00, lembur dihitung dari jam pulang." → "Warehouse staff start at 07:00, overtime counts from end time." / Slip November sudah terbit → November payslips are out, "Cek di menu Slip. Hubungi Admin kalau ada yang tidak sesuai." → "Check the Payslips menu. Contact your Admin if anything looks wrong."

States: unread = dot + subtle bg + medium title (word-free indicator is acceptable here because title weight + "unread" semantics; add visually-hidden "Belum dibaca"/"Unread" label for a11y). Tap item → 09.28.

---

## 09.28 Pengumuman · detail / Announcements · detail — `67:9136` (EN `84:11120`), 390

Layout
```
Status bar h44 · Page header h52 (ikon/arrowLeft + "Pengumuman")
Body p16, column gap14
  Title Inter 22 Medium --text-primary (22px, not a token size)
  Meta row gap8: avatar 22x22 circle bg --bg-active, initials Inter 9 Medium --text-body; "Hendra Wijaya · hari ini 07.40" 13 --text-secondary
  Divider 1px --border-subtle
  Body text 14/20 --text-body, paragraphs separated by a blank line (preserve newlines)
  Attachment row p10/12, gap10, radius --radius-md, border 1 --border-default
    ikon/file · [filename 14 --text-primary / size 12 --text-secondary] (fill) · ikon/download
```

Strings (ID → EN)
- Pengumuman → Announcements
- {admin} · hari ini 07.40 → {admin} · today 07:40
- Sample body: "Toko tutup 25 Desember dan 1 Januari.\n\nShift 24 dan 31 Desember pulang lebih awal pukul 15.00. Absen pulang tetap dilakukan seperti biasa.\n\nSelamat berlibur dan terima kasih untuk kerja kerasnya tahun ini!" → "The store is closed on 25 December and 1 January.\n\nShifts on 24 and 31 December end early at 15:00. Please clock out as usual.\n\nHappy holidays, and thank you for all your hard work this year!" (sample)
- jadwal-libur.pdf → holiday-schedule.pdf · 120 KB (sample)

Behavior: opening marks the announcement read (feeds "Dibaca" count on 07.1). Attachment row downloads the file.

---

## 09.29 Notifikasi / Notifications — `67:9166` (EN `84:11140`), 390

Layout
```
Status bar h44 · Page header h52 (ikon/arrowLeft + "Notifikasi")
Body p16, column gap12
  List card radius --radius-lg, border 1 --border-default, column
    Item row p12/14, gap10, border-bottom 1 --border-subtle (last none)
      unread: bg --bg-subtle, title T14M, right column shows time + 7x7 dot --chart-line (gap6, right aligned)
      read: no bg, title 14 Regular, right column time only
      Icon tile 30x30 radius --radius-md, bg --bg-surface, border 1 --border-default, icon 16
      Text column gap2 (fill): title 14 / subtitle 13 --text-secondary
      Right column: time 12 --text-secondary
```

Strings (ID → EN) — notification templates (sample values)
- Notifikasi → Notifications · Baru → New (time label for just-now)
- Cuti 22–24 Des disetujui → Leave 22–24 Dec approved / Sisa cutimu sekarang 6 hari. → You now have 6 days of leave left. (ikon/circleCheck, unread)
- Pengumuman baru → New announcement / {announcement title} e.g. Libur Natal & tahun baru → Christmas & New Year holiday (ikon/megaphone, unread, "2 jam" → "2 hrs")
- Slip November sudah terbit → November payslips are out / Jumlah diterima Rp4.350.000 → Take-home pay Rp4,350,000 (ikon/wallet, "1 Des" → "1 Dec")
- Izin 20 Nov ditolak → Personal leave 20 Nov rejected / Hari itu ada 2 kasir izin. → Two cashiers were already off that day. (ikon/x; subtitle = admin's rejection reason, sample)
- Jadwal minggu depan sudah ada → Next week's schedule is ready / Sen–Rab shift siang → Mon–Wed afternoon shift (ikon/calendar, "19 Nov")

Typography: page title 17 Medium (not a token size); money in subtitle uses plain Inter in Figma.
