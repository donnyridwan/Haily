# PRD HAILY: HRIS self-host untuk UMKM

| | |
|---|---|
| Versi dokumen | 1.1 (gabungan PRD awal, adendum 10 Des, dan adendum 14 Des 2026) |
| Tanggal | 15 Desember 2026 |
| Status produk | MVP (v1.0) dan fitur v1.1 sudah dibangun; desain ulang tampilan "searchable" sedang dikerjakan di Figma |
| Dokumen terkait | Desain teknis: `docs/superpowers/specs/2026-12-10-haily-technical-design.md` · Rancangan UI frappe-ui: `docs/superpowers/specs/2026-12-14-haily-frappe-ui-design.md` · Indeks desain: `docs/design/README.md` · Figma page "HRIS Versi searchable" |

Bila ada yang bertentangan dengan dokumen lain, PRD ini yang berlaku untuk perilaku produk, dan desain teknis yang berlaku untuk cara membangunnya.

---

## 1. Ringkasan

HAILY adalah HRIS ringan yang dipasang sendiri (self-host) oleh UMKM dengan kurang dari 100 karyawan. Fokusnya usaha di bawah 50 orang. Pemilik usaha memasangnya lewat Docker di komputer atau VPS miliknya, lalu mengatur semuanya dari browser.

Karyawan memakai HAILY dari HP, lewat web atau APK Android. Dari HP mereka bisa:
- absen dengan selfie dan GPS;
- mengajukan cuti, izin, lembur, dan reimbursement;
- membaca slip gaji, pengumuman, dan kebijakan.

Tiga hal yang membedakan HAILY:

1. **Self-host untuk usaha kecil.** Aplikasi dan datanya berjalan di server milik usaha. Fungsi inti tidak bergantung pada email, SMS, notifikasi push, atau layanan pihak ketiga lain.
2. **Gaji diisi manual.** Tidak ada perhitungan otomatis PPh 21, BPJS, atau THR. Admin mengetik angkanya, aplikasi menjumlahkan dan menerbitkan slip.
3. **Bisa dipasang orang non-teknis.** Cukup satu perintah pasang. Setelah aplikasi menyala, semua pengaturan dilakukan lewat panduan di browser.

Acuan arahnya GeniusHR dan Talenta, dengan lingkup yang sengaja jauh lebih kecil. Beberapa fitur absensi mengikuti Absenin.id, dan fitur v1.1 diambil dari Horilla HR lalu dipangkas untuk UMKM.

## 2. Masalah dan pengguna sasaran

**Masalah.** UMKM masih mengurus absen, cuti, dan gaji lewat buku, grup WhatsApp, dan spreadsheet. Akibatnya:
- jam masuk sulit dibuktikan;
- sisa cuti sering diperdebatkan;
- slip gaji dibuat satu per satu.

HRIS berlangganan terasa mahal, rumit, dan menyimpan data karyawan di server orang lain.

**Pengguna:**

| Peran | Siapa | Konteks pakai |
|---|---|---|
| Admin | Pemilik usaha, atau staf yang ditunjuk mengurus HR. Biasanya bukan orang teknis dan bukan praktisi HR | Laptop di kantor dan HP saat di luar. Beberapa menit per hari, lebih lama saat gajian |
| Karyawan | Kasir, barista, staf gudang, kurir, admin kantor | Hampir selalu dari HP, sering hanya beberapa detik per hari untuk absen |

Seorang Admin bisa sekaligus tercatat sebagai karyawan, sehingga staf HR tetap bisa absen dan mengajukan cuti untuk dirinya sendiri.

## 3. Tujuan dan batas

### Tujuan
Produk berhasil kalau satu usaha bisa menjalankan siklus HR bulanannya, dari absen harian sampai slip gaji terbit, tanpa bantuan orang teknis setelah aplikasi menyala.

- Pemilik menyelesaikan setup awal sendiri lewat browser.
- Karyawan bisa absen, mengajukan, dan membaca slip dari HP tanpa pelatihan.
- Admin memproses semua pengajuan dari satu kotak masuk.
- Admin menerbitkan slip semua karyawan untuk satu periode dalam satu sesi kerja.
- Setiap layar nyaman dipakai di HP maupun laptop.

### Bukan tujuan (di luar lingkup)
- Perhitungan otomatis PPh 21, BPJS, dan THR. Gaji juga tidak dihitung otomatis dari absensi, lembur, atau reimbursement.
- Persetujuan berjenjang lewat atasan langsung.
- Kasbon dan pinjaman, cuti setengah hari, cuti pengganti, sisa cuti yang dibawa ke tahun berikutnya, periode larangan cuti, dan denda.
- Absen dengan QR, mesin sidik jari, atau pengenalan wajah.
- Pemantauan lokasi sepanjang jam kerja, dan deteksi kecurangan dengan AI.
- Rencana dan laporan kerja harian, rotasi shift otomatis, dan tukar shift.
- Rekrutmen, penilaian kinerja, helpdesk, proyek, analitik, multi-perusahaan, dan fitur AI.
- Transfer gaji ke bank dan integrasi dengan sistem lain.

### Yang harus dihindari
- Pengaturan yang membutuhkan orang IT setelah aplikasi menyala.
- Layar yang hanya nyaman di laptop, atau hanya nyaman di HP.
- Istilah dan pilihan pengaturan ala HRIS enterprise yang tidak dipahami pemilik UMKM.

## 4. Peran dan hak akses

Ada dua peran: **Admin** dan **Karyawan**. Persetujuan hanya satu tingkat dan selalu dilakukan oleh Admin.
- Akun pertama yang dibuat saat setup otomatis menjadi Admin.
- Admin bisa mengangkat atau mencabut Admin lain.
- Semua Admin punya akses yang sama.

| Area | Admin | Karyawan |
|---|---|---|
| Data karyawan, dokumen, kontrak, barang | Membuat, mengubah, mengunggah | Melihat miliknya sendiri; mengajukan perubahan data diri |
| Surat peringatan (SP) | Menerbitkan | Melihat miliknya sendiri |
| Absensi | Melihat rekap dan foto semua karyawan, mengoreksi, menandai alfa | Absen masuk dan pulang dengan selfie, melihat riwayat sendiri, mengajukan koreksi |
| Jadwal shift | Membuat shift, menyusun jadwal | Melihat jadwalnya sendiri |
| Pengajuan | Menyetujui, menolak, membuat atas nama karyawan, membatalkan yang sudah disetujui | Mengajukan, memantau status, membatalkan yang masih menunggu |
| Gaji dan slip | Mengisi, menerbitkan, membuka kembali | Melihat dan mengunduh slip sendiri |
| Pengumuman, kebijakan, survei | Menulis, menerbitkan, melihat siapa yang sudah membaca, setuju, atau menjawab | Membaca, menyetujui kebijakan, mengisi survei |
| Pengaturan usaha, lokasi, hari libur | Mengatur | Tidak ada akses |
| Log aktivitas | Melihat | Tidak ada akses |

## 5. Lingkup fitur

Fitur dikelompokkan ke dalam empat pola. Modul dalam satu pola memakai layar dan alur yang sama, sehingga pengguna cukup belajar empat cara kerja.

| Pola | Modul | Cara kerja bersama | Versi |
|---|---|---|---|
| Profil karyawan | Data karyawan, dokumen dan kontrak, SP, barang, masa percobaan, proses keluar | Catatan yang menempel pada satu orang, diisi Admin, dilihat pemiliknya | 1.0, sebagian 1.1 |
| Pengajuan | Cuti, izin dan sakit, lembur, reimbursement, koreksi absen, perubahan data diri | Karyawan mengajukan, Admin memutuskan dari satu kotak masuk | 1.0, sebagian 1.1 |
| Kehadiran | Absensi selfie dan GPS, rekap, jadwal shift, hari libur | Jadwal menentukan jam kerja, absen mencatat kenyataannya | 1.0, sebagian 1.1 |
| Gaji dan info | Gaji manual dan slip, pengumuman, kebijakan, survei | Admin mengisi dan menerbitkan, karyawan membaca | 1.0, sebagian 1.1 |

Fondasi untuk keempat pola: setup awal, pengaturan usaha, akun, log aktivitas, pencadangan, dan pembaruan.

## 6. Kebutuhan fungsional

### 6.1 Setup awal
Saat aplikasi pertama kali dibuka, pemilik dipandu sampai aplikasi siap dipakai karyawan pertama. Panduan menampilkan progres langkah ("Langkah 2 dari 6").

| Langkah | Isi | Wajib |
|---|---|---|
| 1. Usaha | Nama usaha, logo (opsional, dipakai di slip), zona waktu | Ya |
| 2. Akun Admin pertama | Nama, nomor HP atau email, kata sandi | Ya |
| 3. Lokasi pertama | Nama, titik di peta (atau lintang/bujur manual bila izin lokasi browser ditolak), radius absen | Tidak |
| 4. Jam kerja | Hari kerja, jam masuk dan pulang per hari, toleransi telat | Tidak |
| 5. Cuti | Jatah cuti tahunan bawaan | Tidak |
| 6. Karyawan pertama | Satu atau beberapa karyawan | Tidak |

- Setiap langkah punya nilai bawaan yang masuk akal: Senin–Sabtu 08.00–17.00, radius 100 m, toleransi telat 10 menit, cuti 12 hari.
- Langkah yang dilewati tampil sebagai daftar tugas di Beranda Admin sampai selesai.
- Panduan diakhiri layar "siap dipakai" yang berisi langkah berikutnya: bagikan undangan dan pasang aplikasi Android.

### 6.2 Pengaturan usaha
- **Profil usaha:** nama, logo, alamat, zona waktu (batas hari dihitung dengan zona ini), dan bahasa bawaan.
- **Lokasi dan cabang:**
  - Usaha mulai dengan satu lokasi. Istilah dan pilihan cabang baru muncul setelah lokasi kedua ditambahkan.
  - Setiap karyawan terdaftar di satu lokasi.
  - Setiap lokasi punya titik dan radius sendiri.
- **Jam kerja dan shift:** jam masuk dan pulang per hari, hari kerja atau libur, dan daftar shift (lihat 6.9).
- **Aturan absen:** toleransi telat, radius lokasi, batas akurasi GPS, wajib selfie, dan validasi lokasi. Selfie dan validasi lokasi bisa dimatikan per usaha.
- **Foto absen:** dihapus otomatis setelah 90 hari. Pilihan lain: 30 hari atau tidak pernah. Admin bisa menghapus foto lama secara manual dan melihat statistik penyimpanan.
- **Jenis cuti dan izin:** bawaannya cuti tahunan, sakit, dan izin. Admin bisa menambah jenis lain dan menentukan mana yang memotong jatah cuti.
- **Kategori reimbursement:** bawaannya transportasi, makan, dan lainnya.
- **Hari libur:** lihat 6.10.
- **Admin:** memberi atau mencabut peran Admin pada karyawan.
- **Aplikasi Android:** tautan dan QR unduhan APK dari server usaha, serta versi minimum yang didukung.
- **Cadangan dan pembaruan:** lihat 6.14.

### 6.3 Akun dan masuk
- Login memakai **nomor HP atau email**, ditambah kata sandi.
- **Undangan:**
  - Admin menambah karyawan, lalu aplikasi membuat tautan undangan. Admin menyalin tautannya, atau menunjukkan QR, dan mengirimnya lewat WhatsApp atau cara lain.
  - Tautan berlaku 7 hari dan sekali pakai. Admin bisa membuat tautan baru kapan saja.
  - Karyawan membuka tautan dan membuat kata sandinya sendiri.
- **Lupa kata sandi:** Admin membuat tautan atur ulang dari profil karyawan. Tautan ini juga berlaku 7 hari dan sekali pakai.
- **Tanpa email/SMS:** aplikasi tidak mengirim email atau SMS, karena server self-host belum tentu bisa mengirimnya.
- **Percobaan masuk gagal:** setelah beberapa kali gagal, masuk dikunci sementara dan layar menampilkan sisa waktu tunggu.
- **Sesi berakhir:** pengguna diminta memasukkan kata sandi lagi tanpa kehilangan isian yang belum disimpan.
- **Status akun** terlihat di daftar karyawan: Belum diundang, Undangan terkirim, Aktif, Nonaktif.

### 6.4 Log aktivitas
- **Yang dicatat:** setiap aksi penting beserta pelaku dan waktunya:
  - koreksi absen dan penandaan alfa;
  - keputusan dan pembatalan pengajuan;
  - perubahan dan penerbitan gaji, serta pembukaan kembali periode;
  - perubahan data karyawan (dengan nilai lama), penerbitan SP, dan proses keluar;
  - perubahan pengaturan, pencadangan, dan pemulihan.
- **Akses:** hanya Admin yang bisa membuka log, dengan saringan jenis aksi, pelaku, dan rentang tanggal.
- **Append-only:** catatan log tidak bisa diubah atau dihapus dari aplikasi.

### 6.5 Profil karyawan
Satu halaman per orang, dengan tab: Ringkasan, Data diri, Kehadiran, Dokumen dan kontrak, Barang, Surat peringatan.

**Data karyawan**
- **Isian wajib:** nama lengkap, jabatan, lokasi, tanggal masuk, status kerja (Tetap, Kontrak, Harian, Magang).
- **Isian opsional:** foto, nomor induk, nomor HP, alamat, tanggal lahir, kontak darurat, rekening bank, jatah cuti khusus, dan **"Masa percobaan sampai"**.
- **Daftar karyawan:**
  - Bisa dicari berdasarkan nama, jabatan, atau nomor HP, lalu disaring berdasarkan lokasi, status kerja, dan status akun.
  - Ada tanda SP aktif dan kontrak yang segera berakhir.
- **Karyawan keluar:** diproses lewat proses keluar (6.5.5), tidak dihapus.

**6.5.1 Dokumen dan kontrak**
- Admin mengunggah file dengan jenis dokumen (KTP, ijazah, kontrak kerja, dll.) dan catatan singkat.
- Format yang diterima: PDF, JPG, PNG, atau WebP, maksimal 12 MB. Foto dikecilkan otomatis. Layar menjelaskan kalau file ditolak.
- Dokumen berjenis kontrak punya tanggal mulai dan berakhir. Beranda Admin menampilkan pengingat **30 hari** sebelum kontrak berakhir.
- Karyawan bisa melihat dan mengunduh dokumen miliknya.

**6.5.2 Surat peringatan (SP)**
- Admin menerbitkan SP dengan tingkat (SP1, SP2, SP3), tanggal terbit, alasan, dan masa berlaku (bawaan 6 bulan). File surat boleh dilampirkan.
- Status berubah otomatis dari Aktif menjadi Kedaluwarsa setelah masa berlakunya lewat.
- Karyawan mendapat pemberitahuan di aplikasi dan bisa melihat SP miliknya beserta riwayatnya.
- SP tidak punya alur persetujuan dan tidak memengaruhi gaji secara otomatis.

**6.5.3 Barang (pencatatan saja)**
- Isian: nama barang, kode atau catatan (ukuran, nomor seri), tanggal diserahkan, dan status Dipegang atau Dikembalikan beserta tanggalnya.
- Tidak ada stok gudang, harga, atau penyusutan.
- Karyawan melihat daftar barang yang dipegangnya di Profil.

**6.5.4 Masa percobaan**
- Beranda Admin menampilkan "Masa percobaan segera berakhir" mulai **14 hari** sebelum tanggalnya, di daftar Perlu tindakan.
- Pengingat hilang setelah tanggalnya lewat atau isiannya dikosongkan.
- Aplikasi tidak mengubah status kerja secara otomatis.

**6.5.5 Proses keluar**
- Dialog berisi:
  - hari terakhir kerja;
  - alasan keluar (mengundurkan diri, kontrak selesai, diberhentikan, lainnya);
  - daftar barang yang harus kembali.
- Akun tetap aktif sampai hari terakhir, lalu nonaktif otomatis keesokan harinya. Hari terakhir tetap masuk rekap dan periode gaji bulan itu.
- Barang yang belum kembali muncul di Beranda Admin sampai ditandai kembali.
- Data, slip, dan riwayat tetap tersimpan. Karyawan bisa diaktifkan lagi.

### 6.6 Pengajuan

**Aturan bersama**
- **Status:** Menunggu, Disetujui, Ditolak, Dibatalkan.
- **Hak karyawan:** membatalkan selama status masih Menunggu.
- **Hak Admin:**
  - Wajib mengisi alasan saat menolak. Alasan terlihat oleh karyawan.
  - Bisa menyetujui atau menolak langsung dari daftar.
  - Bisa membuat pengajuan atas nama karyawan, yang langsung berstatus Disetujui.
  - Bisa membatalkan pengajuan yang sudah disetujui dengan catatan.
- **Kotak masuk Admin:** satu daftar untuk semua jenis, dengan pencarian dan saringan jenis serta lokasi.
- **Keputusan ganda:** kalau dua Admin memutuskan pengajuan yang sama, hanya keputusan pertama yang berlaku. Admin kedua diberi tahu bahwa pengajuan sudah diputuskan.
- **Pemberitahuan di aplikasi:** Admin diberi tahu saat ada pengajuan baru, karyawan diberi tahu saat ada keputusan.

| Jenis | Isian karyawan | Setelah disetujui |
|---|---|---|
| Cuti | Jenis cuti, tanggal mulai dan selesai, alasan | Jatah cuti berkurang, hari itu ditandai Cuti di rekap |
| Izin dan sakit | Jenis, tanggal, alasan, lampiran opsional (mis. surat dokter) | Hari itu ditandai Izin atau Sakit di rekap |
| Lembur | Tanggal, jam mulai dan selesai, keterangan | Jam lembur masuk rekap dan tampil sebagai catatan di layar gaji |
| Reimbursement | Kategori, tanggal, nominal, foto nota | Nominal tampil sebagai catatan di layar gaji sampai ditandai sudah dibayar |
| Koreksi absen (v1.1) | Tanggal (paling jauh 7 hari ke belakang), absen masuk atau pulang, jam yang benar, alasan, bukti opsional | Jam tercatat dengan tanda "dikoreksi"; absen hasil koreksi tidak punya selfie dan lokasi |
| Perubahan data diri (v1.1) | Nomor HP, alamat, kontak darurat, atau rekening; keterangan; bukti opsional | Profil langsung berganti; nilai lama tercatat di log. Rincian menampilkan nilai lama → nilai baru |

**Jatah cuti**
- Jatah tahunan diambil dari nilai bawaan usaha dan bisa diubah per orang.
- Sisa cuti tampil di Beranda karyawan dan di profil.
- Jatah diatur ulang setiap 1 Januari. Sisa tidak dibawa ke tahun berikutnya.
- Satuan cuti adalah hari penuh. Hari libur usaha di dalam rentang cuti tidak memotong jatah.
- Pengajuan yang melebihi sisa cuti tetap bisa dikirim, dengan peringatan untuk karyawan dan Admin.

### 6.7 Absensi
- **Tombol absen:** Beranda karyawan menampilkan satu tombol besar yang berganti antara **Absen masuk** dan **Absen pulang**, beserta jam server, shift hari ini, dan status lokasi.
- **Selfie:**
  - Setelah tombol ditekan, kamera depan terbuka. Foto harus diambil langsung, tidak bisa dari galeri.
  - Foto dikecilkan di HP, lalu dikodekan ulang dan dibersihkan dari data EXIF di server.
  - Selfie adalah bukti untuk Admin. Tidak ada pencocokan wajah otomatis.
- **Izin kamera:** selama selfie diwajibkan, absen tanpa izin kamera tidak bisa dikirim, dan layar menjelaskan cara menyalakannya. Sebelum HP meminta izin pertama kali, ada layar penjelasan singkat soal kamera, lokasi, dan masa simpan foto.
- **Waktu absen selalu memakai jam server, bukan jam HP.** Karena itu absen tidak bisa diantrekan saat offline. Tanpa koneksi, layar meminta karyawan mencoba lagi setelah tersambung.
- **Lokasi:** posisi absen dibandingkan dengan titik dan radius lokasi tempat karyawan terdaftar. Absen dengan masalah lokasi tetap tercatat, tetapi diberi tanda:

  | Kondisi | Tanda |
  |---|---|
  | Di luar radius | "di luar lokasi", bisa disertai catatan karyawan |
  | Tanpa izin lokasi atau tanpa sinyal GPS | "tanpa lokasi" |
  | Akurasi GPS lebih buruk dari batas (bawaan 100 m) | "lokasi kurang akurat" |
  | Aplikasi lokasi palsu terdeteksi (APK Android) | "lokasi palsu" |

  Semua absen bertanda muncul di Admin sebagai **"Perlu dicek"**.
- **Double tap:** dua kali tekan cepat hanya menghasilkan satu catatan absen.
- **Jam acuan:** shift karyawan hari itu. Kalau tidak ada shift, jam kerja usaha untuk hari itu. Shift boleh melewati tengah malam.
- **Status harian** ditentukan otomatis: Hadir, Terlambat, Tidak hadir, Cuti, Izin, Sakit, Libur. Alfa ditandai Admin.
- **Aturan terlambat:** terlambat kalau absen masuk lewat dari jam masuk ditambah toleransi. Bawaan toleransi 10 menit, bisa diubah. Menit telat dihitung **dari jam masuk**, bukan dari akhir toleransi. Contoh untuk shift 08.00:

  | Absen masuk | Status |
  |---|---|
  | 07.58 | Tepat waktu |
  | 08.07 | Tepat waktu (dalam toleransi) |
  | 08.14 | Terlambat 14 menit |

- **Absen pulang:** pulang sebelum jam pulang ditandai "pulang cepat". Hari tanpa absen pulang ditandai "belum absen pulang".
- **Riwayat karyawan:** karyawan melihat riwayat absen sendiri beserta foto, dan detail per hari dengan tombol "Ajukan koreksi absen".

### 6.8 Rekap dan koreksi oleh Admin
- **Rekap harian:**
  - Penghitung per lokasi: sudah masuk, terlambat, belum hadir, belum absen pulang, dan perlu dicek.
  - Urutan bawaan menaruh yang perlu perhatian di atas.
  - Tiap baris bisa dibuka untuk melihat selfie, waktu, dan titik absen di peta, lalu diterima atau ditandai tidak sah.
- **Alfa:** Admin menandai karyawan yang tidak hadir tanpa kabar sebagai **Alfa**. Alfa dihitung terpisah dari Tidak hadir, dan tidak bisa diberikan di hari libur.
- **Koreksi:** Admin bisa menambah atau mengubah catatan absen dengan alasan wajib. Setiap koreksi masuk log, dan barisnya ditandai "dikoreksi" serta bisa disaring.
- **Rekap bulanan per karyawan:** hari hadir, terlambat, total menit telat, tidak hadir, alfa, cuti, izin, sakit, dan total jam lembur.
- **Ekspor:** rekap bisa diunduh sebagai spreadsheet.

### 6.9 Jadwal shift
- Admin membuat shift dengan nama, jam masuk, dan jam pulang.
- Jadwal disusun di tabel mingguan: baris berisi karyawan, kolom berisi hari, dan tiap sel berisi satu shift atau Libur.
- Tombol "Salin dari minggu lalu" mengisi minggu ini dengan susunan minggu sebelumnya.
- Karyawan melihat jadwalnya untuk minggu ini dan minggu depan.
- Usaha tanpa shift tidak perlu mengatur apa pun. Semua karyawan mengikuti jam kerja bawaan.

### 6.10 Hari libur (v1.1)
- Halaman Pengaturan › Hari libur berisi daftar tanggal, nama, jenis (Nasional, Cuti bersama, Khusus usaha), dan sakelar **"Usaha libur"**.
- Daftar libur nasional dan cuti bersama ikut terpasang bersama aplikasi dan diperbarui lewat pembaruan aplikasi, tanpa layanan luar. Tombol "Isi libur nasional <tahun>" menambahkan daftar tahun itu.
- Admin bisa menambah libur khusus usaha, untuk semua lokasi atau satu lokasi.
- Di hari libur dengan sakelar menyala, karyawan berstatus Libur: tidak dihitung Tidak hadir, tidak bisa ditandai Alfa, dan tidak memotong cuti.
- Karyawan yang tetap absen di hari libur tercatat Hadir biasa.
- Sakelar dimatikan kalau usaha tetap buka di hari itu.

### 6.11 Gaji manual dan slip
Gaji sepenuhnya diisi manual. Tidak ada angka yang ditarik otomatis dari absensi, lembur, atau reimbursement. Semua nominal disimpan sebagai Rupiah bulat.

**Periode gaji**
- Gaji dikelola per periode bulanan. Admin membuat periode (bulan dan tanggal bayar) dan mendapat tabel berisi semua karyawan aktif.
- Pilihan "Salin dari bulan lalu" mengisi periode baru dengan angka periode sebelumnya.

**Isian per karyawan**
- Gaji pokok, tunjangan, dan potongan. Tunjangan dan potongan boleh terdiri dari beberapa baris berlabel, misalnya "uang makan" atau "potongan BPJS".
- **Dibayar = gaji pokok + tunjangan − potongan.**
- Pajak atau BPJS yang dipotong usaha dimasukkan sebagai baris potongan.

**Catatan pendamping (hanya informasi)**
- Di samping tiap karyawan tampil: hadir, terlambat, tidak hadir, alfa, jam lembur yang disetujui, reimbursement yang belum dibayar, dan catatan bebas Admin.
- **Catatan ini tidak pernah mengubah angka gaji.**
- Kolom catatan mendapat ruang lebar di layar gaji.

**Penerbitan**
- Periode berstatus **Draf** sampai diterbitkan.
- Sebelum menerbitkan, Admin melihat ringkasan (jumlah slip, total, tanggal bayar) dan memilih apakah karyawan diberi pemberitahuan di aplikasi.
- Karyawan baru bisa melihat slip setelah periode **Diterbitkan**.
- Admin bisa membuka kembali periode yang sudah terbit untuk koreksi. Pembukaan kembali tercatat beserta pelakunya.

**Slip dan rekap**
- Slip memuat nama dan logo usaha, nama dan jabatan karyawan, periode, rincian tiap baris, dan jumlah dibayar. Karyawan bisa mengunduhnya sebagai PDF.
- Rekap periode menampilkan total yang dibayarkan dan bisa diunduh sebagai spreadsheet.

| Nama | Gaji pokok | Tunjangan | Potongan | Dibayar | Catatan pendamping |
|---|---:|---:|---:|---:|---|
| Rina | Rp4.500.000 | Rp350.000 | Rp0 | Rp4.850.000 | Lembur 4 j; uang makan |
| Dimas | Rp4.200.000 | Rp200.000 | Rp300.000 | Rp4.100.000 | Lembur 8 j; potongan seragam Rp300.000 |

### 6.12 Pengumuman dan kebijakan
**Pengumuman**
- Admin menulis judul, isi, dan lampiran opsional, ditujukan ke semua karyawan atau satu lokasi.
- Karyawan melihat pengumuman terbaru di Beranda, dengan tanda untuk yang belum dibaca.
- Admin melihat jumlah dan daftar yang sudah atau belum membaca.

**Kebijakan perusahaan (v1.1)**
- Letaknya di menu Info, tab Kebijakan.
- Berbeda dari pengumuman, kebijakan berlaku terus dan bisa dibaca kapan saja dari Profil karyawan.
- Setiap perubahan isi menaikkan versi. Karyawan menekan "Saya sudah membaca dan memahami".
- Admin melihat jumlah yang sudah menyetujui versi terbaru, dan siapa yang belum.
- Kebijakan baru atau yang diperbarui muncul sebagai pemberitahuan dan tanda "baru" di Profil.

### 6.13 Survei (v1.1)
- **Letak:** menu Info, tab Survei.
- **Pertanyaan:** tipe Pilihan, Isian singkat, atau Skala 1–5. Masing-masing wajib atau boleh dilewati.
- **Sasaran dan anonimitas:**
  - Survei ditujukan ke semua karyawan atau satu lokasi.
  - Penjawab bisa terlihat oleh Admin, atau anonim. Survei anonim hanya menampilkan rekap.
  - Pilihan anonim tidak bisa diubah setelah survei diterbitkan.
- **Status:** Draf, Berjalan, Selesai. Survei bisa ditutup manual atau otomatis pada tanggal yang diatur.
- **Untuk karyawan:** kartu survei tampil di Beranda HP sampai karyawan menjawab atau survei ditutup. Pertanyaan ditampilkan dengan progres. Jawaban tidak bisa diubah setelah dikirim.
- **Hasil:** grafik batang untuk Pilihan dan Skala, rata-rata Skala, jawaban Isian (kecuali anonim), daftar yang belum menjawab, dan unduhan spreadsheet.

### 6.14 Cadangan, pembaruan, dan aplikasi Android
- **Cadangan otomatis harian.** Admin bisa membuat cadangan kapan saja dan mengunduh cadangan tertentu.
- **Database selalu dicadangkan otomatis sebelum migrasi atau pembaruan.** Kalau pembaruan gagal, database dikembalikan dari cadangan itu, dan Admin melihat penjelasannya.
- **Pemulihan:** cadangan dari menu Pengaturan bisa dipulihkan lewat perintah `haily restore <zip>`, yang juga dipakai `deploy/install.sh restore`.
- **Pembaruan:** pemberitahuan versi baru tampil di Pengaturan.
- **APK Android:**
  - Diunduh dari server usaha sendiri.
  - Tampilannya diperbarui otomatis dari server, tanpa pasang ulang APK.
  - Kalau APK lebih lama dari versi minimum yang dibutuhkan server, aplikasi meminta pengguna memperbaruinya.
  - Pada pemakaian pertama, APK meminta alamat server usaha, diketik atau dipindai dari QR.
  - Pengguna iPhone memakai web.

### 6.15 Keadaan khusus yang harus dirancang
Setiap layar utama punya keadaan berikut bila relevan. Rancangannya ada di Figma page "HRIS Versi searchable".
- **Memuat:** kerangka (skeleton), bukan layar kosong.
- **Kosong:** keterangan singkat dan langkah berikutnya, misalnya "Undang karyawan pertama".
- **Tanpa hasil pencarian:** saran kata lain dan tombol hapus saringan.
- **Galat isian:** di dekat isiannya, dengan kalimat yang menjelaskan cara memperbaiki.
- **Galat sistem:** server tidak terjangkau, galat tak terduga (dengan kode galat yang bisa disalin), halaman tidak ditemukan, sesi berakhir, sedang memperbarui.
- **Berhasil:** setiap alur penting berakhir di layar atau toast berhasil yang jelas: absen tercatat, pengajuan terkirim, slip diterbitkan, setup selesai.
- **Aksi berdampak besar** meminta konfirmasi, dengan tombol merah untuk aksi yang merusak: menerbitkan gaji, menonaktifkan atau memproses keluar karyawan, memulihkan cadangan, menghapus pengumuman, menolak pengajuan.

## 7. Alur utama
Setiap alur harus bisa diselesaikan tanpa membuka menu pengaturan.

1. **Hari pertama usaha:**
   - Pemilik membuka alamat aplikasi dan menyelesaikan panduan setup.
   - Pemilik menambah karyawan dan membagikan tautan undangan.
   - Karyawan membuka tautan, membuat kata sandi, dan langsung tiba di Beranda dengan tombol absen.
2. **Hari kerja karyawan:**
   - Karyawan membuka aplikasi. Beranda menampilkan tombol absen, shift hari ini, sisa cuti, dan info terbaru.
   - Karyawan menekan **Absen masuk**. Pada pemakaian pertama, HP meminta izin kamera dan lokasi.
   - Karyawan mengambil selfie, lalu melihat konfirmasi jam server dan status lokasinya.
   - Sepanjang hari, karyawan bisa mengajukan dari tombol **Ajukan**.
   - Saat pulang, karyawan menekan **Absen pulang** dan mengambil selfie lagi.
3. **Pengajuan sampai keputusan:**
   - Setiap pengajuan berakhir Disetujui, Ditolak, atau Dibatalkan.
   - Setelah disetujui, jatah cuti, rekap kehadiran, profil, atau catatan gaji diperbarui sesuai jenisnya.
4. **Hari kerja Admin:**
   - Admin membuka Beranda dan melihat daftar Perlu tindakan: pengajuan menunggu, absen perlu dicek, kontrak dan masa percobaan yang segera berakhir, barang belum kembali, dan tugas setup.
   - Admin memproses kotak masuk.
   - Admin memeriksa rekap hari itu, lalu mengoreksi atau menandai alfa bila perlu.
5. **Gajian bulanan:**
   - Admin membuat periode dan menyalin dari bulan lalu.
   - Admin mengubah angka yang berbeda sambil melihat catatan pendamping.
   - Admin memeriksa total, lalu menerbitkan.
   - Karyawan diberi tahu dan membuka slipnya.
   - Admin menandai reimbursement yang ikut dibayarkan sebagai sudah dibayar.

## 8. Navigasi dan prinsip UI/UX

### 8.1 Arah tampilan: "searchable"
Pencarian menjadi pintu utama:
- Beranda Admin dibuka dengan kotak pencarian besar dan saran pencarian.
- `⌘K` atau `/` membuka pencarian global yang menampilkan karyawan, pengajuan, slip, dan perintah, dikelompokkan per jenis.
- Halaman daftar memakai pola yang sama: judul, kotak cari dengan token saringan, chip saringan dengan jumlah, lalu tabel atau daftar.

Tampilannya netral dan tenang:
- kanvas putih;
- warna hanya untuk status, dan selalu disertai kata;
- bayangan berlapis halus;
- tema terang, gelap, dan ikuti sistem.

Rancangan lengkapnya ada di Figma page "HRIS Versi searchable": 173 layar, termasuk keadaan memuat, kosong, gagal, dan berhasil.

### 8.2 Menu Admin (laptop: panel samping 240 px)

| Menu | Isi |
|---|---|
| Beranda | Pencarian, Perlu tindakan, kehadiran hari ini, pintasan |
| Karyawan | Daftar, profil (ringkasan, data diri, kehadiran, dokumen dan kontrak, barang, SP), undangan, proses keluar |
| Kehadiran | Rekap harian, rekap bulanan, jadwal shift |
| Pengajuan | Kotak masuk semua jenis, riwayat |
| Gaji | Periode gaji, slip |
| Info | Pengumuman, Kebijakan, Survei |
| Pengaturan | Profil usaha, lokasi, jam kerja dan shift, aturan absen, hari libur, cuti dan reimbursement, Admin, log aktivitas, cadangan dan pembaruan, aplikasi Android, tampilan, penyimpanan foto |

- **Panel samping** juga memuat pencarian global, notifikasi, dan menu akun (profil, tema, bahasa, keluar).
- **Admin di HP:** tab bawah berbentuk dock mengambang (Beranda, Karyawan, Pengajuan, Kehadiran) dengan tombol cari terpisah. Gaji, Info, dan Pengaturan berada di menu Lainnya.
- **Dua tampilan:** Admin yang juga karyawan bisa berpindah antara "Kelola usaha" dan "Akun saya".

### 8.3 Menu karyawan (HP)

| Tab | Isi |
|---|---|
| Beranda | Tombol absen, jam server, shift hari ini, sisa cuti, kehadiran bulan ini, info dan survei terbaru |
| Kehadiran | Riwayat absen, detail hari, jadwal shift minggu ini dan depan |
| Pengajuan | Daftar pengajuan sendiri dan tombol Ajukan |
| Slip | Daftar dan detail slip gaji |

- Tab bawah berbentuk dock mengambang, dengan tombol cari bulat terpisah.
- Profil dibuka dari avatar di Beranda dan berisi:
  - data diri, dokumen, SP;
  - kebijakan perusahaan, barang saya, ajukan perubahan data;
  - bahasa dan tema, keluar.
- Karyawan di laptop memakai tampilan yang sama dalam kolom HP selebar 480 px.

### 8.4 Prinsip
1. **Beranda menjawab "apa yang perlu saya lakukan sekarang".** Karyawan melihat tombol absen, Admin melihat Perlu tindakan.
2. **Tindakan tersering paling dekat.** Absen hanya dua langkah dari Beranda: tekan tombol, ambil selfie. Menyetujui pengajuan cukup satu ketukan dari kotak masuk.
3. **Bahasa sehari-hari.** Pakai Bahasa Indonesia yang biasa dipakai pemilik UMKM ("Ajukan cuti", "Gaji"), bukan istilah HR. Semua teks lewat i18n, dan server mengirim kode galat, bukan kalimat.
4. **Nilai bawaan di setiap pengaturan.** Pengaturan lanjutan disembunyikan sampai dibutuhkan.
5. **Tabel di laptop menjadi kartu di HP.** Ada satu titik pecah di 768 px.
6. **Status selalu dengan kata**, tidak pernah dengan warna saja.
7. **Layar kosong menunjukkan langkah berikutnya.** Layar memuat memakai kerangka.
8. **Progres terlihat:** langkah setup, jumlah yang sudah membaca atau menyetujui, dan checklist proses keluar.
9. **Isian menerima input yang berantakan.** Nomor HP boleh pakai spasi atau tanda hubung, dan nominal boleh ditulis "85rb". Angka ditampilkan dalam kelompok yang mudah dibaca: 0812-3456-7890, 523 019 8841.
10. **Target sentuh minimal 44 px di HP.** Aksi utama di HP memakai tombol besar di bagian bawah.
11. **Aksi merusak berwarna merah dan meminta konfirmasi** dengan satu kalimat penjelasan, tanpa peringatan berulang.

## 9. Kebutuhan non-fungsional

| Aspek | Kebutuhan |
|---|---|
| Platform | Satu biner server (Rust) yang juga menyajikan aplikasi web, bundel pembaruan APK, dan file APK. Docker multi-arsitektur (amd64, arm64). SQLite sebagai database |
| Akses dari internet | HTTPS wajib, karena kamera dan GPS di browser hanya jalan di alamat aman. Jalur yang direkomendasikan dan dipandu saat pemasangan adalah Cloudflare Tunnel |
| Performa | 100 absen masuk dalam 5 menit di server satu inti, dengan p95 kurang dari 1 detik. Beranda karyawan termuat cepat di HP kelas menengah |
| Ukuran | Image Docker dan pemakaian RAM saat diam dijaga kecil; dependensi baru diperiksa dampaknya |
| Waktu | Semua waktu disimpan dalam UTC. Batas hari memakai zona waktu usaha. Waktu absen selalu jam server |
| Uang | Rupiah bulat (bilangan bulat), tanpa pecahan |
| Privasi | Selfie hanya dari kamera depan langsung; dikecilkan, dibersihkan dari EXIF, dan dihapus sesuai masa simpan. Data hanya ada di server usaha |
| Keamanan | Kata sandi di-hash; tautan undangan dan atur ulang sekali pakai dan berbatas waktu; masuk dikunci sementara setelah percobaan gagal berulang; log aktivitas append-only; CSP ketat |
| Bahasa | Indonesia (bawaan) dan Inggris, dipilih per pengguna |
| Tema | Terang, gelap, dan ikuti sistem; warna hanya lewat token semantik |
| Perangkat | Laptop (acuan lebar 1280 px) dan HP (acuan 390 px). Android WebView lama didukung lewat polyfill dan fallback CSS |
| Ketahanan data | Cadangan harian otomatis, cadangan sebelum setiap migrasi, dan pemulihan dari file cadangan |

## 10. Ukuran keberhasilan
Produk dinilai dari seberapa cepat orang non-teknis menyelesaikan tugas inti tanpa bantuan. Angka di bawah adalah target awal yang perlu diuji dengan pengguna nyata.

| Tugas | Target |
|---|---|
| Pemilik menyelesaikan panduan setup setelah aplikasi menyala | ≤ 15 menit |
| Karyawan baru absen pertama sejak membuka tautan undangan | ≤ 3 menit, tanpa dibantu |
| Karyawan absen harian sejak aplikasi dibuka | ≤ 15 detik, termasuk selfie |
| Admin memutuskan satu pengajuan dari kotak masuk | ≤ 2 ketukan |
| Admin menerbitkan slip 50 karyawan pada periode kedua | ≤ 30 menit |

Produk dianggap tervalidasi kalau **tiga UMKM nyata** menjalankan satu siklus bulanan penuh, dari absen harian sampai slip gaji terbit, di instalasi mereka sendiri.

## 11. Keputusan produk

| Hal | Pilihan | Alternatif yang tidak dipilih |
|---|---|---|
| Nama | HAILY | — |
| Siapa yang login | Admin dan karyawan | Hanya Admin |
| Identitas login | Nomor HP atau email | Hanya salah satu |
| Gaji | Input manual | Hitung otomatis PPh 21 dan BPJS |
| Lembur dan reimbursement di gaji | Tampil sebagai catatan pendamping | Otomatis menambah gaji |
| Cara absen | Tombol di HP dengan selfie dan GPS | QR, input Admin, pengenalan wajah |
| Fungsi selfie | Bukti foto untuk Admin | Pencocokan wajah otomatis |
| Absen di luar radius atau tanpa lokasi | Tercatat dan ditandai "Perlu dicek" | Diblokir |
| Absen tanpa izin kamera | Tidak bisa dikirim selama selfie diwajibkan | Tercatat tanpa foto |
| Penyimpanan foto absen | Dihapus setelah 90 hari, bisa diubah | Disimpan tanpa batas |
| Tidak hadir tanpa kabar | Admin menandai Alfa | Alfa otomatis |
| Toleransi telat | Bawaan 10 menit; menit telat dihitung dari jam masuk | Dihitung dari akhir toleransi |
| Persetujuan | Satu tingkat oleh Admin | Berjenjang lewat atasan |
| Peran Admin | Semua Admin punya akses sama | Akses per modul |
| Struktur usaha | Satu lokasi, cabang bisa ditambah | Multi-cabang sejak awal |
| Perangkat | HP dan laptop setara; web dan APK Android | Hanya web; aplikasi toko aplikasi |
| Bahasa dan tema | Indonesia dan Inggris; terang, gelap, sistem | Hanya Indonesia |
| Undangan karyawan | Tautan yang disalin Admin, 7 hari, sekali pakai | Email atau SMS otomatis |
| Pemasang | Pemilik usaha sendiri, dengan Docker dan Cloudflare Tunnel | Orang IT; jasa pemasangan |
| Pencadangan | Harian otomatis, sebelum migrasi, dan unduh dari Pengaturan | Diurus sendiri oleh pemilik |
| Log aktivitas | Masuk sejak MVP, append-only | Hanya riwayat koreksi absen |
| Jadwal shift | Tabel mingguan sederhana dengan salin minggu lalu | Rotasi otomatis dan tukar shift |
| Fitur v1.1 dari Horilla | Kebijakan, perubahan data, masa percobaan, koreksi absen, hari libur, proses keluar, barang, survei | Kasbon, cuti setengah hari, rekrutmen, penilaian kinerja, dll. (lihat §3) |

### Fitur yang diambil dari Absenin.id

| Fitur | Keputusan | Alasan |
|---|---|---|
| Foto selfie saat absen | Diambil | Bukti sederhana tanpa perangkat tambahan |
| Tandai Alfa | Diambil | Membedakan tidak hadir tanpa kabar dari cuti, izin, dan sakit |
| Log audit | Diambil | Usaha perlu tahu siapa mengubah absen dan gaji |
| Jam kerja per hari | Diambil | Banyak usaha punya jam berbeda di hari Sabtu |
| Batas akurasi GPS dan sakelar validasi lokasi | Diambil | Mengurangi keluhan saat GPS meleset |
| Penghitung dan urutan prioritas review absensi | Diambil | Admin langsung melihat siapa yang perlu ditindak |
| Hapus foto absen berkala | Diambil | Penyimpanan server usaha terbatas |
| Masa berlaku undangan | Diambil | Tautan lama tidak bisa dipakai orang lain |
| Rencana dan laporan kerja harian | Ditunda | Modul baru di luar siklus absen sampai gaji |
| Perangkat QR di tempat kerja | Ditunda | Butuh perangkat tambahan di tiap lokasi |
| Absen hanya dari jaringan kantor | Ditunda | Pengaturan jaringan sulit bagi pemilik non-teknis |
| Pemantauan lokasi berkala | Tidak diambil | Menyangkut privasi karyawan, dan web tidak bisa mengirim lokasi saat tidak dibuka |
| Face ID dan passkey | Tidak diambil | Menyimpan data wajah menambah risiko privasi |
| Deteksi anomali dengan AI | Tidak diambil | Butuh layanan AI di luar server usaha |

## 12. Batasan, asumsi, dan risiko

**Batasan**
- Aplikasi dipasang lewat Docker di server milik usaha.
- Satu instalasi melayani satu usaha, dengan satu atau beberapa lokasi.

**Asumsi**
- Setiap karyawan punya smartphone dengan internet, GPS, dan kamera depan.
- Pengguna Android bisa memasang APK dari luar toko aplikasi; pengguna iPhone memakai web.

| Risiko | Dampak | Penanganan |
|---|---|---|
| Aplikasi harus bisa diakses dari internet lewat HTTPS | Tanpa HTTPS, kamera dan GPS tidak jalan, jadi absen tidak berfungsi | Cloudflare Tunnel dipandu saat pemasangan |
| Pemilik non-teknis memasang Docker sendiri | Calon pengguna berhenti sebelum mencoba | Satu perintah pasang (`deploy/install.sh`) dan panduan bergambar |
| Data hanya ada di server usaha | Kehilangan server berarti kehilangan data gaji dan absensi | Cadangan otomatis, unduh cadangan, dan pemulihan |
| Foto selfie menumpuk | Penyimpanan penuh; foto wajah adalah data pribadi | Foto dikecilkan, dibersihkan dari EXIF, dihapus otomatis; karyawan diberi tahu sebelum absen pertama |
| Instalasi tersebar sulit diperbarui | Pengguna tertinggal di versi lama yang bermasalah | Pemberitahuan versi baru, pembaruan APK otomatis dari server, versi APK minimum |
| GPS bisa dipalsukan atau meleset | Rekap tidak sepenuhnya bisa dipercaya | Selfie, tanda "Perlu dicek", deteksi lokasi palsu di APK, koreksi Admin. Sisa risiko diterima |
| Server mati saat jam masuk | Karyawan tidak bisa absen | Layar "server tidak terjangkau" dengan langkah cek; Admin bisa mencatat absen manual |

## 13. Setelah v1.1
- Persetujuan berjenjang lewat atasan langsung.
- **Usulan dari desain searchable (belum dibangun):**
  - tanda "sudah dicek" per karyawan di periode gaji, dengan progresnya;
  - status baca slip;
  - sematkan pengumuman;
  - tanda pengajuan yang menunggu lebih dari 3 hari.
- Hak akses Admin per modul. Contohnya ada di desain searchable: Pengaturan › Admin dan halaman "Tidak punya akses". Saat ini belum ada di produk.
- Cara pemilik memulihkan akunnya sendiri kalau ia satu-satunya Admin, misalnya perintah di server. Desain searchable menampilkan perintah `haily reset-owner`, tetapi perintah ini belum ada.
- Impor karyawan dari spreadsheet.
- Absen dengan QR atau hanya dari jaringan kantor.
- Templat surat SP dan paklaring.
- Pemberitahuan lewat WhatsApp atau notifikasi HP.

## 14. Pertanyaan terbuka
1. Apa model bisnisnya: gratis, berbayar sekali, atau jasa pemasangan?
2. Apakah perlu periode gaji mingguan atau harian untuk pekerja harian?
3. Apakah impor karyawan dari spreadsheet masuk versi berikutnya?
4. Apakah usulan dari desain searchable (§13: hak akses per modul, tanda sudah dicek, status baca slip, sematkan pengumuman) akan dibangun, atau dihapus dari desain?
5. Bagaimana pemilik memulihkan akunnya kalau ia satu-satunya Admin dan lupa kata sandi?

## 15. Selisih desain "searchable" dengan PRD
Desain di Figma page "HRIS Versi searchable" dibuat cepat dalam jumlah besar. Bagian berikut perlu diselaraskan sebelum dipakai sebagai acuan kode:

| Di desain | Seharusnya menurut PRD |
|---|---|
| "Percobaan" tampil sebagai jenis kerja, setara Tetap/Kontrak/Harian | Status kerja: Tetap, Kontrak, Harian, Magang. Masa percobaan adalah isian tanggal terpisah (§6.5) |
| Matriks akses per modul di Pengaturan › Admin, layar "Tidak punya akses" | Semua Admin punya akses sama (§4); akses per modul masih usulan (§13) |
| Perintah `haily reset-owner` di layar Lupa kata sandi | Perintah belum ada (§13). Untuk saat ini, Admin lain membuat tautan atur ulang |
| Format tanggal 04/01/2027 di beberapa isian | Tanggal ditampilkan seperti "4 Jan 2027" |
| Tautan atur ulang kata sandi "berlaku 24 jam" | Berlaku 7 hari, sama seperti undangan (§6.3) |
| Batas unggah dokumen "5 MB" | 12 MB; foto dikecilkan otomatis (§6.5.1) |
| Tanda "sudah dicek" di gaji, status baca slip, pengumuman disematkan, tanda "lewat 3 hari" di kotak masuk | Belum ada di produk; masih usulan (§13) |
| Sebagian angka gaji dan jumlah karyawan per lokasi | Contoh data saja, tidak mengikat |

## Riwayat dokumen
- **PRD awal:** lingkup MVP, alur, navigasi, keputusan, risiko.
- **10 Des 2026:**
  - Nama HAILY.
  - Login HP atau email.
  - Dua bahasa dan mode gelap.
  - APK Android.
  - Pencadangan dari Pengaturan.
  - Cloudflare Tunnel.
- **14 Des 2026:** delapan fitur v1.1:
  - kebijakan;
  - perubahan data;
  - masa percobaan;
  - koreksi absen;
  - hari libur;
  - proses keluar;
  - barang;
  - survei.
- **15 Des 2026 (dokumen ini):**
  - Semua digabung menjadi satu dokumen, dan tabel yang rusak diperbaiki.
  - Ditambahkan aturan telat dengan contoh, keadaan khusus layar, kebutuhan non-fungsional, dan arah tampilan "searchable".
  - Ditambahkan daftar selisih desain dengan PRD.
  - Pertanyaan terbuka yang sudah terjawab dipindah ke keputusan.
