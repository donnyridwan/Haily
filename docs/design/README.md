# HAILY — Desain

> **Sejak 14 Desember 2026 Figma bukan lagi acuan.** Tampilan dibangun ulang dengan komponen dan pola [frappe-ui](https://ui.frappe.io/) (lihat `docs/superpowers/specs/2026-12-14-haily-frappe-ui-design.md`); warna memakai token frappe-ui. Halaman ini tetap berguna untuk daftar istilah ID↔EN dan riwayat desain.

Sumber desain lama ada di Figma:

- File: `JNdFjAreICfOeiLakvgKcE` — https://www.figma.com/design/JNdFjAreICfOeiLakvgKcE/
- Gaya yang dipakai: **Trackly**. Page Rackwise, Teera, dan Searchable hanya eksplorasi lama; abaikan.

| Page | Node | Isi |
|---|---|---|
| Desain HRIS · Trackly | `33:855` | Versi utama, Bahasa Indonesia, mode terang. Juga berisi komponen. |
| Trackly EN | `84:855` | Layar yang sama dalam bahasa Inggris (dipakai sebagai acuan `en.json`). |
| Trackly Dark | `88:9510` | Layar EN dengan mode gelap. |

Buka node langsung: `https://www.figma.com/design/JNdFjAreICfOeiLakvgKcE/?node-id=<id dengan - bukan :>`, misalnya `node-id=53-1106`.

Kalau server MCP Figma tersedia di sesi Claude Code, pakai `get_design_context` / `get_screenshot` dengan `fileKey` dan `nodeId` di atas untuk mengambil detail tiap layar.

## Token

- Warna, radius, dan tipografi lama: `tokens.css` (sudah dihapus; lihat riwayat git), diekspor dari koleksi variabel "HRIS Tema" (mode `Trackly` = terang, `Trackly Dark` = gelap).
- Font: **Inter** untuk teks, **Space Mono** untuk angka, jam, nominal, dan kode. Space Mono tidak punya Medium, jadi pakai Regular (Bold untuk penekanan).
- Ukuran layar acuan: laptop 1280×832, HP 390×844.

## Komponen (page Trackly)

| Komponen | Node | Catatan |
|---|---|---|
| Tombol | `34:879` | Varian Jenis (Primer, Sekunder, Hantu, Bahaya…) × Ukuran |
| Lencana | `34:895` | Status: teks + warna, tidak pernah warna saja |
| Sidebar | `34:896` | 7 menu admin, kartu setup ringkas, baris akun "Kelola usaha" |
| Tab Bar Karyawan | `34:1057` | 5 tab; aktif = ikon + label hitam + penanda 2px di atas |
| Tab Bar Admin | `34:1088` | Beranda, Karyawan, Pengajuan, Kehadiran, Lainnya |
| Pustaka ikon | `49:2235` | 72 ikon bergaya Lucide (`ikon/<nama>`) |
| Latar titik | `76:9481` | Pola titik untuk layar masuk & setup |

Ikon yang dipakai: home, users, userPlus, userX, user, clock, inbox, wallet, megaphone, settings, history, search, check, more, bell, help, chevronDown, chevronRight, chevronLeft, updown, mapPin, mapPinOff, file, plus, calendar, download, upload, arrowUp, arrowDown, arrowLeft, arrowRight, x, eye, building, sort, filter, layers, circleDash, circleCheck, circleX, alert, triangle, info, camera, cameraOff, flag, folder, trash, edit, send, image, lock, unlock, key, copy, link, message, paperclip, database, refresh, repeat, logout, receipt, bars, shield, smartphone, sun, heart, timer, banknote, mail, minus, globe.

## Daftar layar (page Trackly, Bahasa Indonesia)

Page EN dan Dark punya urutan dan nomor layar yang sama; cari dengan nomor layarnya (mis. "04.2").

### 01 Masuk & setup — `52:1817`
| Layar | Node |
|---|---|
| 01.1 Masuk | `76:9485` |
| 01.2 Setup 1 · Usaha | `80:9606` |
| 01.3 Setup 2 · Akun Admin | `80:9764` |
| 01.4 Setup 3 · Lokasi | `80:9924` |
| 01.5 Setup 4 · Jam kerja | `80:10090` |
| 01.6 Setup 5 · Cuti | `80:10281` |
| 01.7 Setup 6 · Karyawan pertama | `80:10488` |
| 01.8 Setup selesai | `81:9623` |

### 02 Beranda — `53:2257`
| Layar | Node |
|---|---|
| 02.1 Beranda | `53:1106` |
| 02.2 Beranda · usaha baru | `53:1482` |
| 02.3 Beranda · notifikasi | `53:1729` |
| 02.4 Beranda · menu akun (pilih bahasa ID/EN) | `53:2002` |

### 03 Karyawan — `54:2993`
| Layar | Node |
|---|---|
| 03.1 Karyawan · daftar | `54:1789` |
| 03.2 Karyawan · kosong | `54:2260` |
| 03.3 Karyawan · tambah karyawan | `54:2435` |
| 03.4 Karyawan · tautan undangan | `54:2731` |
| 03.5 Profil · data diri | `55:2653` |
| 03.6 Profil · dokumen & kontrak | `55:2947` |
| 03.7 Profil · unggah dokumen | `55:3566` |
| 03.8 Profil · SP | `55:3284` |
| 03.9 Profil · terbitkan SP | `55:3796` |
| 03.10 Profil · nonaktifkan | `55:3989` |
| 03.11 Profil · atur ulang kata sandi | `55:4189` |

### 04 Kehadiran — `56:5085`
| Layar | Node |
|---|---|
| 04.1 Kehadiran · rekap harian | `56:3769` |
| 04.2 Kehadiran · detail absen | `56:4209` |
| 04.3 Kehadiran · koreksi absen | `56:4510` |
| 04.4 Kehadiran · tandai alfa | `56:4806` |
| 04.5 Kehadiran · rekap bulanan | `57:4502` |
| 04.6 Kehadiran · jadwal shift | `57:4911` |
| 04.7 Kehadiran · kelola shift | `57:5304` |

### 05 Pengajuan — `58:6266`
| Layar | Node |
|---|---|
| 05.1 Pengajuan · kotak masuk | `58:4887` |
| 05.2 Pengajuan · melebihi sisa cuti | `58:5163` |
| 05.3 Pengajuan · reimbursement disetujui | `58:5436` |
| 05.4 Pengajuan · tolak | `58:5704` |
| 05.5 Pengajuan · buat atas nama karyawan | `58:5885` |
| 05.6 Pengajuan · kosong | `58:6122` |

### 06 Gaji — `60:7375`
| Layar | Node |
|---|---|
| 06.1 Gaji · daftar periode | `60:5615` |
| 06.2 Gaji · periode draf | `60:5864` |
| 06.3 Gaji · ubah gaji karyawan | `60:6214` |
| 06.4 Gaji · konfirmasi terbitkan | `60:6514` |
| 06.5 Gaji · periode diterbitkan | `60:6764` |
| 06.6 Gaji · pratinjau slip | `60:7099` |

### 07 Pengumuman — `61:6916`
| Layar | Node |
|---|---|
| 07.1 Pengumuman · daftar | `61:6429` |
| 07.2 Pengumuman · tulis | `61:6654` |
| 07.3 Pengumuman · kosong | `61:6789` |

### 08 Pengaturan — `61:7828`
| Layar | Node |
|---|---|
| 08.1 Pengaturan · profil usaha | `61:6917` |
| 08.2 Pengaturan · lokasi | `61:7132` |
| 08.3 Pengaturan · tambah lokasi | `61:7400` |
| 08.4 Pengaturan · jam kerja | `61:7532` |
| 08.5 Pengaturan · aturan absen | `62:7504` |
| 08.6 Pengaturan · cuti & reimbursement | `62:7735` |
| 08.7 Pengaturan · admin | `62:8004` |
| 08.8 Pengaturan · log aktivitas | `62:8231` |
| 08.9 Pengaturan · cadangan & pembaruan | `62:8548` |

### 09 HP Karyawan — `63:8668`
| Layar | Node |
|---|---|
| 09.01 Undangan · buat kata sandi | `63:8219` |
| 09.02 Masuk | `63:8261` |
| 09.03 Beranda · belum absen | `63:8293` |
| 09.04 Beranda · sudah masuk | `63:8402` |
| 09.05 Beranda · selesai hari ini | `63:8511` |
| 09.06 Izin kamera & lokasi | `63:8623` |
| 09.07 Kamera ditolak | `64:8389` |
| 09.08 Kamera selfie | `64:8425` |
| 09.09 Absen berhasil | `64:8455` |
| 09.10 Absen · di luar lokasi | `64:8488` |
| 09.11 Kehadiran · riwayat | `64:8530` |
| 09.12 Kehadiran · detail hari | `64:8659` |
| 09.13 Kehadiran · jadwal shift | `64:8700` |
| 09.14 Pengajuan · daftar | `66:8534` |
| 09.15 Pengajuan · kosong | `66:8668` |
| 09.16 Ajukan · pilih jenis | `66:8730` |
| 09.17 Ajukan · cuti | `66:8849` |
| 09.18 Ajukan · izin atau sakit | `66:8897` |
| 09.19 Ajukan · lembur | `66:8958` |
| 09.20 Ajukan · reimbursement | `66:9011` |
| 09.21 Pengajuan terkirim | `66:9067` |
| 09.22 Pengajuan · detail menunggu | `67:8774` |
| 09.23 Pengajuan · detail ditolak | `67:8828` |
| 09.24 Slip · daftar | `67:8881` |
| 09.25 Slip · detail | `67:8986` |
| 09.26 Slip · kosong | `67:9032` |
| 09.27 Pengumuman · daftar | `67:9082` |
| 09.28 Pengumuman · detail | `67:9136` |
| 09.29 Notifikasi | `67:9166` |
| 09.30 Profil | `67:9230` |
| 09.31 Profil · dokumen saya | `67:9340` |
| 09.32 Profil · surat peringatan | `67:9399` |
| 09.33 Pengajuan · konfirmasi batal | `67:9476` |

### 10 HP Admin — `68:9804`
| Layar | Node |
|---|---|
| 10.1 Beranda admin | `68:9042` |
| 10.2 Karyawan | `68:9176` |
| 10.3 Pengajuan | `68:9308` |
| 10.4 Pengajuan · tolak | `68:9427` |
| 10.5 Kehadiran | `68:9513` |
| 10.6 Lainnya | `68:9650` |
| 10.7 Gaji | `68:9734` |

### 11 Fitur v1.1 — `98:8601`
Hanya di page Trackly (belum ada versi EN dan Dark). Rincian aturan ada di adendum 14 Desember 2026 di `docs/prd.md`. Sudah dibangun di kode (fungsi lengkap; detail visual akan mengikuti perombakan tampilan berikutnya).

| Layar | Node |
|---|---|
| 11.1 Beranda · pengingat masa percobaan | `98:8602` |
| 11.2 Pengajuan · koreksi absen | `98:8997` |
| 11.3 Pengajuan · perubahan data | `98:9154` |
| 11.4 Profil · barang | `98:9553` |
| 11.5 Profil · proses keluar | `98:9930` |
| 11.6 Pengaturan · hari libur | `98:10301` |
| 11.7 Pengumuman · kebijakan | `98:10635` |
| 11.8 Pengumuman · survei | `98:10883` |
| 11.9 Survei · buat | `98:11126` |
| 11.10 Survei · hasil | `99:9894` |
| 11.11 HP · Kehadiran · detail hari belum pulang | `99:10202` |
| 11.12 HP · Ajukan koreksi absen | `99:10256` |
| 11.13 HP · Profil dengan menu baru | `99:10325` |
| 11.14 HP · Ajukan perubahan data | `99:10469` |
| 11.15 HP · Kebijakan · baca | `100:10116` |
| 11.16 HP · Survei · isi | `100:10147` |
| 11.17 HP · Beranda · ada survei | `100:10216` |

### Section di page lain
| Section | Trackly EN | Trackly Dark |
|---|---|---|
| 01 Sign in & setup | `84:856` | `88:9511` |
| 02 Home | `84:1770` | `88:10425` |
| 03 Employees | `84:2584` | `88:11250` |
| 04 Attendance | `84:4612` | `88:13278` |
| 05 Requests | `84:6475` | `88:15141` |
| 06 Payroll | `84:7361` | `88:16027` |
| 07 Announcements | `84:8700` | `88:17366` |
| 08 Settings | `84:8938` | `88:17604` |
| 09 Employee mobile | `84:9888` | `88:18554` |
| 10 Admin mobile | `84:11376` | `88:20042` |

## Istilah ID ↔ EN

| ID | EN |
|---|---|
| Absen masuk / pulang | Clock in / out |
| Cuti | Leave |
| Izin | Personal leave / Time off |
| Sakit | Sick |
| Lembur | Overtime |
| Alfa | Unexcused |
| Tidak hadir | Absent |
| Toleransi terlambat | Late grace period |
| SP (Surat Peringatan) 1–3 | Warning 1–3 |
| PKWT | Fixed-term contract |
| Catatan pendamping | Reference notes |
| Gaji pokok / Tunjangan / Potongan / Diterima | Base salary / Allowances / Deductions / Take-home |
| Slip gaji | Payslip |
| Terbitkan | Publish |
| Toko Pusat / Cabang Timur (contoh data) | Main Store / East Branch |
