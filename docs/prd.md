
# PRD: HRIS Self-Host untuk UMKM
 · 
## Ringkasan
Produk ini adalah HRIS ringan yang dipasang sendiri lewat Docker oleh UMKM dengan kurang dari 100 karyawan, dengan fokus pada usaha di bawah 50 orang. Pemilik usaha memasang dan mengelolanya sendiri. Karyawan memakainya dari HP untuk absen dengan selfie dan GPS, mengajukan cuti, dan melihat slip gaji.
Acuan arahnya adalah GeniusHR dan Talenta, tetapi lingkupnya sengaja jauh lebih kecil. Beberapa fitur absensi mengikuti gagasan dari aplikasi absensi Absenin.id. Tiga hal yang membedakan produk ini:
Self-host untuk usaha kecil. Aplikasi dan datanya berjalan di server milik usaha itu sendiri.
Gaji diisi manual. Tidak ada perhitungan otomatis PPh 21 dan BPJS. Admin mengetik gaji pokok, tunjangan, dan potongan, lalu aplikasi menerbitkan slip.
Dipasang oleh orang non-teknis. Setelah aplikasi menyala, seluruh pengaturan dilakukan lewat panduan di browser.
Dokumen ini mencakup fitur MVP, alur utama, serta arah navigasi dan UI/UX. Arsitektur dan pilihan teknologi dibahas di dokumen terpisah.
## Tujuan dan batas MVP
MVP berhasil kalau satu usaha bisa menjalankan siklus HR bulanannya, dari absen harian sampai slip gaji, tanpa bantuan orang teknis setelah aplikasi menyala.
### Tujuan
Pemilik usaha menyelesaikan setup awal sendiri lewat browser.
Karyawan absen, mengajukan, dan membaca slip dari HP tanpa pelatihan.
Admin memproses semua pengajuan dari satu kotak masuk.
Admin menerbitkan slip gaji semua karyawan untuk satu periode dalam satu sesi kerja.
Setiap layar nyaman dipakai di HP maupun laptop.
### Di luar MVP
Perhitungan otomatis PPh 21, BPJS, dan THR.
Gaji yang dihitung otomatis dari absensi, lembur, atau reimbursement.
Persetujuan berjenjang lewat atasan langsung.
Kasbon dan pinjaman karyawan.
Absen dengan QR, mesin sidik jari, atau pengenalan wajah.
Pemantauan lokasi karyawan sepanjang jam kerja.
Deteksi kecurangan absen secara otomatis.
Rencana dan laporan kerja harian karyawan.
Rotasi shift otomatis dan tukar shift antar karyawan.
Rekrutmen, penilaian kinerja, analitik, dan fitur AI.
Transfer gaji ke bank dan integrasi dengan sistem lain.
### Yang harus dihindari
Pengaturan yang membutuhkan orang IT setelah aplikasi menyala.
Layar yang hanya nyaman di laptop, atau hanya nyaman di HP.
Istilah dan pilihan pengaturan ala HRIS enterprise yang tidak dipahami pemilik UMKM.
## Pengguna dan peran
MVP memiliki dua peran: Admin dan Karyawan. Persetujuan hanya satu tingkat dan selalu dilakukan oleh Admin.
Admin adalah pemilik usaha atau staf yang ditunjuk mengurus HR. Akun pertama yang dibuat saat setup otomatis menjadi Admin, dan Admin bisa mengangkat Admin lain. Admin biasanya bukan orang teknis dan bukan praktisi HR profesional.
Karyawan memakai aplikasi hampir selalu dari HP, sering kali hanya beberapa detik per hari untuk absen.
Seorang Admin bisa sekaligus tercatat sebagai karyawan, sehingga staf HR tetap bisa absen dan mengajukan cuti untuk dirinya sendiri.
Area
Admin
Karyawan
Data karyawan, dokumen, kontrak
Membuat, mengubah, mengunggah
Melihat miliknya sendiri
SP
Menerbitkan
Melihat miliknya sendiri
Absensi
Melihat rekap dan foto absen semua karyawan, mengoreksi, menandai alfa
Absen masuk dan pulang dengan selfie, melihat riwayat sendiri
Jadwal shift
Membuat shift, menyusun jadwal
Melihat jadwalnya sendiri
Cuti, izin, lembur, reimbursement
Menyetujui atau menolak
Mengajukan, memantau status
Gaji dan slip
Mengisi, menerbitkan
Melihat slip miliknya sendiri
Pengumuman
Menulis, menerbitkan
Membaca
Pengaturan usaha dan lokasi
Mengatur
Tidak ada akses
Log aktivitas
Melihat
Tidak ada akses
## Lingkup MVP
MVP berisi sepuluh modul yang dikelompokkan ke dalam empat pola. Modul dalam satu pola memakai layar dan alur yang sama, sehingga pengguna cukup belajar empat cara kerja, bukan sepuluh.
Pola
Modul
Cara kerja bersama
Profil karyawan
Data karyawan, dokumen &amp; kontrak, SP
Catatan yang menempel pada satu orang, diisi Admin, dilihat pemiliknya
Pengajuan
Cuti &amp; izin, lembur, reimbursement
Karyawan mengajukan, Admin memutuskan dari satu kotak masuk
Kehadiran
Absensi selfie dan GPS, jadwal shift
Jadwal menentukan jam kerja, absen mencatat kenyataannya
Gaji &amp; info
Gaji manual + slip, pengumuman
Admin mengisi dan menerbitkan, karyawan membaca
Setup awal, pengaturan usaha, dan log aktivitas menjadi fondasi keempat pola ini dan dijelaskan lebih dulu.
## Setup awal dan pengaturan usaha
Saat aplikasi pertama kali dibuka, pemilik usaha dipandu mengisi pengaturan dasar lewat browser sampai aplikasi siap dipakai karyawan pertama.
### Panduan setup
Usaha: nama usaha dan logo (logo opsional, dipakai di slip gaji).
Akun Admin pertama: nama, identitas login, kata sandi.
Lokasi pertama: nama lokasi, titik di peta, dan radius absen dalam meter.
Jam kerja: hari kerja serta jam masuk dan pulang untuk tiap hari.
Cuti: jatah cuti tahunan bawaan per karyawan.
Karyawan pertama: tambah satu atau beberapa karyawan, bisa dilewati.
Ketentuan:
Langkah 1 dan 2 wajib. Langkah lain bisa dilewati dan diisi nanti.
Langkah yang dilewati tampil sebagai daftar tugas di beranda Admin sampai selesai.
Setiap langkah punya nilai bawaan yang masuk akal, misalnya Senin-Sabtu 08.00-17.00, radius 100 meter, dan cuti 12 hari.
### Pengaturan usaha
Lokasi dan cabang. Usaha mulai dengan satu lokasi. Istilah dan pilihan cabang baru muncul di layar setelah lokasi kedua ditambahkan. Setiap karyawan terdaftar di satu lokasi.
Jam kerja. Jam masuk dan pulang diatur per hari, dan tiap hari bisa ditandai sebagai hari kerja atau libur.
Aturan absen. Admin mengatur toleransi terlambat, radius lokasi, batas akurasi GPS, wajib selfie, dan validasi lokasi. Selfie dan validasi lokasi bisa dimatikan per usaha.
Foto absen. Foto absen dihapus otomatis setelah 90 hari. Admin bisa mengubahnya menjadi 30 hari atau tidak pernah, dan bisa menghapus foto lama secara manual.
Jenis cuti dan izin. Bawaan: cuti tahunan, sakit, izin. Admin bisa menambah jenis lain dan menentukan mana yang memotong jatah cuti.
Kategori reimbursement. Bawaan: transportasi, makan, lainnya.
Admin lain. Admin bisa memberi atau mencabut peran Admin pada karyawan.
### Akun karyawan
Admin menambah karyawan, lalu aplikasi membuat tautan undangan yang bisa disalin dan dikirim Admin lewat WhatsApp atau cara lain.
Tautan undangan berlaku 7 hari. Admin bisa membuat tautan baru kapan saja.
Karyawan membuka tautan itu dan membuat kata sandinya sendiri.
Kalau karyawan lupa kata sandi, Admin membuat tautan atur ulang dari profil karyawan.
Aplikasi tidak bergantung pada pengiriman email atau SMS, karena server self-host belum tentu bisa mengirimnya.
### Log aktivitas
Log aktivitas mencatat setiap aksi penting beserta pelaku dan waktunya.
Yang dicatat: koreksi absen, penandaan alfa, keputusan pengajuan, perubahan dan penerbitan gaji, perubahan data karyawan, penerbitan SP, dan perubahan pengaturan.
Hanya Admin yang bisa membuka log, dengan saringan jenis aksi, pelaku, dan rentang tanggal.
Catatan log tidak bisa diubah atau dihapus dari aplikasi.
## Profil karyawan
Profil karyawan adalah satu halaman per orang yang memuat data diri, dokumen dan kontrak, serta riwayat SP. Admin mengisi semuanya, dan karyawan hanya bisa melihat profilnya sendiri.
### Data karyawan
Wajib: nama lengkap, jabatan, lokasi, tanggal masuk, status kerja (tetap, kontrak, harian, magang).
Opsional: foto, nomor induk karyawan, nomor HP, alamat, tanggal lahir, kontak darurat, rekening bank.
Daftar karyawan bisa dicari berdasarkan nama dan disaring berdasarkan lokasi dan status kerja.
Karyawan yang keluar dinonaktifkan, bukan dihapus. Datanya tetap tersimpan, tetapi akunnya tidak bisa login.
Karyawan yang ingin mengubah datanya meminta Admin. Pengajuan perubahan data oleh karyawan belum ada di MVP.
### Dokumen dan kontrak
Admin mengunggah file ke profil karyawan dengan jenis dokumen, misalnya KTP, ijazah, atau kontrak kerja, dan catatan singkat.
Dokumen berjenis kontrak memiliki tanggal mulai dan tanggal berakhir.
Beranda Admin menampilkan pengingat 30 hari sebelum sebuah kontrak berakhir.
Karyawan bisa melihat dan mengunduh dokumen miliknya.
### SP (Surat Peringatan)
Admin menerbitkan SP dari profil karyawan dengan mengisi tingkat (SP1, SP2, SP3), tanggal terbit, alasan, dan masa berlaku.
Masa berlaku bawaan 6 bulan dan bisa diubah per SP.
File surat bisa dilampirkan, tetapi tidak wajib.
Status SP berubah otomatis dari aktif menjadi kedaluwarsa setelah masa berlakunya lewat.
Karyawan menerima pemberitahuan di aplikasi dan bisa melihat SP miliknya beserta riwayatnya.
SP tidak memiliki alur persetujuan dan tidak memengaruhi gaji secara otomatis.
## Pengajuan
Cuti, izin, lembur, dan reimbursement memakai satu alur yang sama: karyawan mengajukan dari HP, dan Admin memutuskan dari satu kotak masuk.
### Aturan bersama
Status pengajuan: Menunggu, Disetujui, Ditolak, Dibatalkan.
Karyawan bisa membatalkan pengajuannya selama masih Menunggu.
Admin wajib mengisi alasan saat menolak.
Kotak masuk Admin menampilkan semua jenis pengajuan dalam satu daftar, dengan saringan jenis dan lokasi.
Admin bisa menyetujui atau menolak langsung dari daftar tanpa membuka detail.
Admin bisa membuat pengajuan atas nama karyawan, misalnya saat karyawan sakit. Pengajuan itu langsung berstatus Disetujui.
Admin bisa membatalkan pengajuan yang sudah disetujui dengan mengisi catatan.
Admin mendapat pemberitahuan di aplikasi saat ada pengajuan baru. Karyawan mendapat pemberitahuan saat ada keputusan.
### Per jenis
Jenis
Isian karyawan
Setelah disetujui
Cuti
Jenis cuti, tanggal mulai dan selesai, alasan
Jatah cuti berkurang, hari itu ditandai cuti di rekap kehadiran
Izin dan sakit
Jenis, tanggal, alasan, lampiran opsional
Hari itu ditandai izin atau sakit di rekap kehadiran
Lembur
Tanggal, jam mulai dan selesai, keterangan
Jam lembur masuk rekap dan tampil sebagai catatan di layar gaji
Reimbursement
Kategori, tanggal, nominal, foto nota
Nominal tampil sebagai catatan di layar gaji sampai ditandai sudah dibayar
### Jatah cuti
Setiap karyawan memiliki jatah cuti tahunan yang diambil dari nilai bawaan usaha dan bisa diubah Admin per orang.
Sisa cuti tampil di beranda karyawan dan di profilnya.
Jatah diatur ulang setiap 1 Januari. Sisa cuti tidak dibawa ke tahun berikutnya.
Pengajuan yang melebihi sisa cuti tetap bisa dikirim, dengan peringatan bagi karyawan dan Admin.
Satuan cuti adalah hari penuh. Cuti setengah hari belum ada di MVP.
## Kehadiran
Karyawan absen masuk dan pulang dengan satu tombol di HP. Aplikasi mengambil selfie, lalu mencatat waktu dan lokasi GPS-nya. Jadwal shift menentukan jam kerja yang dipakai untuk menilai absen itu.
### Absensi
Beranda karyawan menampilkan satu tombol besar yang berganti antara Absen masuk dan Absen pulang.
Setelah tombol ditekan, kamera depan terbuka dan karyawan mengambil selfie. Foto harus diambil langsung dari kamera, tidak bisa dipilih dari galeri.
Selfie berfungsi sebagai bukti yang dilihat Admin. Aplikasi tidak mencocokkan wajah secara otomatis.
Selama selfie diwajibkan, absen tanpa izin kamera tidak bisa dikirim. Aplikasi menampilkan cara menyalakan izin kamera.
Waktu absen memakai jam server, bukan jam HP.
Lokasi absen dibandingkan dengan titik dan radius lokasi tempat karyawan terdaftar.
Absen di luar radius tetap tercatat dan ditandai "di luar lokasi" untuk Admin.
Absen tanpa izin lokasi atau tanpa sinyal GPS tetap tercatat dan ditandai "tanpa lokasi".
Absen dengan akurasi GPS lebih buruk dari batas yang diatur ditandai "lokasi kurang akurat". Batas bawaan 100 meter.
Jam kerja acuan adalah shift karyawan pada hari itu. Kalau tidak ada shift, acuannya jam kerja usaha untuk hari itu.
Status harian ditentukan otomatis: Hadir, Terlambat, Tidak hadir, Cuti, Izin, Sakit, Libur.
Terlambat berarti absen masuk melewati jam masuk ditambah toleransi. Toleransi bawaan 10 menit dan bisa diubah Admin.
Absen pulang sebelum jam pulang ditandai "pulang cepat".
Hari tanpa absen pulang ditandai "belum absen pulang".
Karyawan bisa melihat riwayat absennya sendiri beserta fotonya.
### Rekap dan koreksi oleh Admin
Rekap harian menampilkan penghitung per lokasi: sudah masuk, terlambat, belum hadir, belum absen pulang, dan perlu perhatian.
Urutan bawaan menaruh yang perlu perhatian di atas: belum hadir, belum absen pulang, lalu absen yang bertanda.
Tiap baris bisa dibuka untuk melihat selfie, waktu, dan titik lokasi absen di peta.
Admin menandai karyawan yang tidak hadir tanpa kabar sebagai Alfa. Alfa dihitung terpisah dari Tidak hadir.
Rekap bulanan per karyawan menampilkan jumlah hari hadir, terlambat, tidak hadir, alfa, cuti, izin, sakit, dan total jam lembur.
Rekap bulanan bisa diunduh sebagai file spreadsheet.
Admin bisa menambah atau mengubah catatan absen dengan mengisi alasan. Setiap koreksi masuk ke log aktivitas.
Baris yang pernah dikoreksi ditandai "dikoreksi" dan bisa disaring.
### Jadwal shift
Admin membuat shift dengan nama, jam masuk, dan jam pulang. Shift boleh melewati tengah malam.
Jadwal disusun di tabel mingguan: baris berisi karyawan, kolom berisi hari, dan tiap sel berisi satu shift atau Libur.
Tombol "Salin dari minggu lalu" mengisi jadwal minggu ini dengan susunan minggu sebelumnya.
Karyawan melihat jadwalnya untuk minggu ini dan minggu depan.
Usaha yang tidak memakai shift tidak perlu mengatur apa pun. Semua karyawan mengikuti jam kerja bawaan.
## Gaji dan info
Gaji sepenuhnya diisi manual oleh Admin: gaji pokok, tunjangan, dan potongan per karyawan, lalu aplikasi menjumlahkan dan menerbitkan slip. Tidak ada angka yang ditarik otomatis dari absensi, lembur, atau reimbursement.
### Gaji manual
Gaji dikelola per periode bulanan. Admin membuka satu periode dan mendapat tabel berisi semua karyawan aktif.
Untuk tiap karyawan Admin mengisi gaji pokok, tunjangan, dan potongan. Jumlah diterima dihitung sebagai gaji pokok ditambah tunjangan dikurangi potongan.
Tunjangan dan potongan bisa terdiri dari beberapa baris berlabel, misalnya "uang makan" atau "potongan BPJS".
Tombol "Salin dari bulan lalu" mengisi periode baru dengan angka periode sebelumnya.
Di samping tiap karyawan tampil catatan pendamping untuk periode itu: jumlah hadir, terlambat, tidak hadir, dan alfa, total jam lembur yang disetujui, dan reimbursement yang belum dibayar. Catatan ini hanya informasi dan tidak mengubah angka gaji.
Usaha yang memotong pajak atau BPJS memasukkannya sebagai baris potongan.
Contoh tabel periode:
Nama
Gaji pokok
Tunjangan
Potongan
Diterima
Rina
Rp4.000.000
Rp500.000
Rp150.000
Rp4.350.000
Budi
Rp3.500.000
Rp300.000
Rp0
Rp3.800.000
### Slip gaji
Periode berstatus Draf sampai Admin menerbitkannya. Karyawan baru bisa melihat slip setelah periode Diterbitkan.
Slip memuat nama dan logo usaha, nama dan jabatan karyawan, periode, rincian tiap baris, dan jumlah diterima.
Karyawan melihat daftar slipnya per periode dan bisa mengunduhnya sebagai PDF.
Admin bisa membuka kembali periode yang sudah terbit untuk koreksi. Pembukaan kembali tercatat beserta siapa yang melakukannya.
Rekap periode menampilkan total gaji yang dibayarkan dan bisa diunduh sebagai file spreadsheet.
### Pengumuman
Admin menulis pengumuman dengan judul, isi, dan lampiran opsional.
Pengumuman ditujukan ke semua karyawan atau ke satu lokasi.
Karyawan melihat pengumuman terbaru di beranda, dengan tanda untuk yang belum dibaca.
## Alur utama
Lima alur berikut mencakup hampir semua pemakaian harian dan bulanan. Setiap alur harus bisa diselesaikan tanpa membuka menu pengaturan.
### Hari pertama usaha
Pemilik membuka alamat aplikasi dan menyelesaikan panduan setup.
Pemilik menambah karyawan dan mengirim tautan undangan ke masing-masing orang.
Karyawan membuka tautan, membuat kata sandi, dan langsung tiba di beranda dengan tombol absen.
### Hari kerja karyawan
Karyawan membuka aplikasi dan melihat beranda: tombol absen, shift hari ini, sisa cuti, dan pengumuman terbaru.
Karyawan menekan Absen masuk. Pada pemakaian pertama, HP meminta izin kamera dan lokasi.
Karyawan mengambil selfie dan mengirimnya.
Aplikasi menampilkan konfirmasi berisi jam absen dan status lokasinya.
Sepanjang hari, karyawan bisa membuat pengajuan dari tombol Ajukan.
Karyawan menekan Absen pulang dan mengambil selfie lagi.
### Pengajuan sampai keputusan
Setiap pengajuan berakhir di salah satu dari tiga status: Disetujui, Ditolak, atau Dibatalkan.
Karyawan bisa membatalkan selama pengajuan masih menunggu. Setelah disetujui, jatah cuti, rekap kehadiran, atau catatan gaji diperbarui sesuai jenis pengajuannya.
### Hari kerja Admin
Admin membuka beranda dan melihat daftar hal yang perlu tindakan: pengajuan yang menunggu, absen yang bertanda, kontrak yang segera berakhir, dan tugas setup yang belum selesai.
Admin memproses kotak masuk pengajuan.
Admin memeriksa rekap kehadiran hari itu lalu mengoreksi catatan atau menandai alfa bila perlu.
### Gajian bulanan
Admin membuka periode baru dan menekan "Salin dari bulan lalu".
Admin mengubah angka yang berbeda sambil melihat catatan pendamping tiap karyawan.
Admin memeriksa total periode, lalu menerbitkannya.
Karyawan menerima pemberitahuan dan membuka slipnya.
Admin menandai reimbursement yang ikut dibayarkan sebagai sudah dibayar.
## Navigasi dan prinsip UI/UX
Karyawan dan Admin memakai aplikasi yang sama dengan menu yang berbeda: lima tab untuk karyawan, tujuh menu untuk Admin. Semua layar dirancang setara untuk HP dan laptop.
### Menu karyawan
Tab
Isi
Beranda
Tombol absen, shift hari ini, sisa cuti, pengumuman terbaru, status pengajuan terakhir
Kehadiran
Riwayat absen, jadwal shift minggu ini dan minggu depan
Pengajuan
Daftar pengajuan sendiri dan tombol Ajukan
Slip
Daftar slip gaji per periode
Profil
Data diri, dokumen, SP, keluar dari akun
### Menu Admin
Menu
Isi
Beranda
Hal yang perlu tindakan dan ringkasan kehadiran hari ini
Karyawan
Daftar karyawan, profil, dokumen, SP
Kehadiran
Rekap harian, rekap bulanan, jadwal shift
Pengajuan
Kotak masuk semua jenis pengajuan
Gaji
Periode gaji dan slip
Pengumuman
Daftar dan penulisan pengumuman
Pengaturan
Usaha, lokasi, jam kerja, aturan absen, jenis cuti, Admin, log aktivitas
Di laptop, menu Admin tampil sebagai panel samping.
Di HP, menu Admin tampil sebagai tab bawah berisi Beranda, Karyawan, Pengajuan, Kehadiran, dan Lainnya. Gaji, Pengumuman, dan Pengaturan berada di bawah Lainnya.
Admin yang juga karyawan bisa berpindah antara tampilan "Kelola usaha" dan "Akun saya".
### Prinsip
Beranda menjawab "apa yang perlu saya lakukan sekarang". Karyawan melihat tombol absen, Admin melihat daftar yang perlu tindakan.
Tindakan tersering paling dekat. Absen dua langkah dari beranda: tekan tombol, lalu ambil selfie. Menyetujui pengajuan satu ketukan dari kotak masuk.
Bahasa sehari-hari. Label memakai Bahasa Indonesia yang dipakai pemilik UMKM, misalnya "Ajukan cuti" dan "Gaji", bukan istilah HR.
Nilai bawaan di setiap pengaturan. Aplikasi bisa dipakai tanpa mengubah satu pun pengaturan lanjutan.
Tabel di laptop menjadi kartu di HP. Tabel lebar seperti gaji dan jadwal shift tampil sebagai daftar kartu per karyawan di layar kecil.
Status dengan kata dan warna. Status tidak pernah disampaikan dengan warna saja.
Layar kosong menunjukkan langkah berikutnya. Misalnya daftar karyawan kosong menampilkan tombol tambah karyawan.
Konfirmasi untuk tindakan berdampak besar. Menerbitkan slip dan menonaktifkan karyawan meminta konfirmasi.
## Batasan, asumsi, dan risiko
Risiko terbesar produk ini ada pada pemasangan: pemilik usaha non-teknis harus membuat aplikasi self-host bisa diakses dengan aman dari HP karyawan.
### Batasan
Aplikasi dipasang lewat Docker di server milik usaha.
Satu instalasi melayani satu usaha, dengan satu atau beberapa lokasi.
Fungsi inti tidak bergantung pada layanan pihak ketiga seperti pengiriman email atau SMS.
### Asumsi
Aplikasi berupa web responsif yang dibuka dari browser HP dan laptop, tanpa aplikasi dari toko aplikasi.
Setiap karyawan memiliki smartphone dengan internet, GPS, dan kamera depan.
Antarmuka berbahasa Indonesia, mata uang Rupiah, dan zona waktu diatur per usaha.
### Risiko
Risiko
Dampak
Arah penanganan
Aplikasi harus bisa diakses dari internet lewat alamat aman (HTTPS)
Browser HP hanya memberi akses lokasi GPS dan kamera pada alamat aman, jadi tanpa ini absen tidak berfungsi
Dibahas di dokumen teknis. Pemasangan harus memandu langkah ini atau mengotomatiskannya
Pemilik non-teknis memasang Docker sendiri
Banyak calon pengguna berhenti sebelum sempat mencoba
Dibahas di dokumen teknis. Targetnya satu perintah pasang dan panduan bergambar
Data hanya ada di server usaha
Kehilangan server berarti kehilangan data gaji dan absensi
Pencadangan otomatis dan tombol unduh cadangan di Pengaturan
Foto selfie menumpuk di server usaha
Penyimpanan cepat penuh, dan foto wajah adalah data pribadi karyawan
Foto dikecilkan sebelum disimpan dan dihapus otomatis setelah 90 hari. Karyawan diberi tahu soal penyimpanan foto saat absen pertama
Instalasi tersebar sulit diperbarui
Pengguna tertinggal di versi lama yang bermasalah
Pemberitahuan versi baru di Pengaturan
Lokasi GPS bisa dipalsukan atau meleset
Rekap kehadiran tidak sepenuhnya bisa dipercaya
MVP menerima risiko ini. Selfie, tanda pada absen, dan koreksi Admin menjadi pengaman
Sepuluh modul dalam satu MVP
Waktu bangun panjang sebelum ada yang bisa dicoba pengguna
Dibangun bertahap sesuai urutan di bagian terakhir
## Ukuran keberhasilan
MVP dinilai dari seberapa cepat orang non-teknis menyelesaikan lima tugas inti tanpa bantuan. Angka di bawah adalah usulan target awal yang perlu diuji dengan pengguna nyata.
Tugas
Target usulan
Pemilik menyelesaikan panduan setup setelah aplikasi menyala
Paling lama 15 menit
Karyawan baru absen pertama sejak membuka tautan undangan
Paling lama 3 menit, tanpa dibantu
Karyawan absen harian sejak aplikasi dibuka
Paling lama 15 detik, termasuk selfie
Admin memutuskan satu pengajuan dari kotak masuk
Paling banyak 2 ketukan
Admin menerbitkan slip untuk 50 karyawan pada periode kedua
Paling lama 30 menit
MVP dianggap tervalidasi kalau tiga UMKM nyata menjalankan satu siklus bulanan penuh, dari absen harian sampai slip gaji terbit, di instalasi mereka sendiri.
## Keputusan dan langkah berikutnya
Tujuh keputusan produk sudah diambil, sepuluh masih berupa usulan yang perlu dikonfirmasi, dan delapan pertanyaan masih terbuka.
### Keputusan produk
Hal
Pilihan
Alternatif yang tidak dipilih
Status
Siapa yang login
Admin dan karyawan
Hanya Admin; karyawan dengan akses terbatas
Diputuskan
Gaji
Input manual
Hitung otomatis PPh 21 dan BPJS
Diputuskan
Cara absen
Tombol di HP dengan selfie dan GPS
QR di tempat kerja, input oleh Admin, pengenalan wajah
Diputuskan
Persetujuan
Satu tingkat oleh Admin
Atasan langsung lalu Admin; diatur per usaha
Diputuskan
Struktur usaha
Satu lokasi, cabang bisa ditambah
Hanya satu lokasi; multi-cabang sejak awal
Diputuskan
Perangkat
HP dan laptop setara
Laptop dulu; HP dulu
Diputuskan
Pemasang
Pemilik usaha sendiri
Orang IT; pemasangan sebagai jasa
Diputuskan
Lembur dan reimbursement di gaji
Tampil sebagai catatan, tidak dijumlahkan otomatis
Otomatis menambah gaji
Usulan
Absen di luar radius
Tercatat dan ditandai
Diblokir
Usulan
Fungsi selfie
Bukti foto yang dilihat Admin
Pencocokan wajah otomatis
Usulan
Absen tanpa izin kamera
Tidak bisa dikirim selama selfie diwajibkan
Tercatat tanpa foto dan ditandai
Usulan
Penyimpanan foto absen
Dihapus otomatis setelah 90 hari, bisa diubah Admin
Disimpan tanpa batas waktu
Usulan
Tidak hadir tanpa kabar
Admin menandai Alfa
Ditandai Alfa secara otomatis
Usulan
Log aktivitas
Masuk MVP
Hanya riwayat koreksi absen
Usulan
Jadwal shift
Tabel mingguan sederhana
Rotasi otomatis dan tukar shift
Usulan
Isian tunjangan dan potongan
Beberapa baris berlabel, bisa disalin dari bulan lalu
Satu angka tunjangan dan satu angka potongan
Usulan
Undangan karyawan
Tautan yang disalin Admin, berlaku 7 hari
Email atau SMS otomatis
Usulan
### Fitur yang diambil dari Absenin.id
Delapan fitur Absenin.id masuk MVP, tiga ditunda ke setelah MVP, dan tiga tidak diambil.
Fitur Absenin.id
Keputusan
Alasan
Foto selfie saat absen
Masuk MVP
Bukti sederhana tanpa perangkat tambahan
Tandai Alfa
Masuk MVP
Membedakan tidak hadir tanpa kabar dari cuti, izin, dan sakit
Log audit
Masuk MVP
Usaha perlu tahu siapa mengubah absen dan gaji
Jam kerja per hari
Masuk MVP
Banyak usaha punya jam berbeda di hari Sabtu
Batas akurasi GPS dan sakelar validasi lokasi
Masuk MVP
Mengurangi keluhan saat GPS meleset
Penghitung dan urutan prioritas review absensi
Masuk MVP
Admin langsung melihat siapa yang perlu ditindak
Hapus foto absen berkala
Masuk MVP
Penyimpanan server usaha terbatas
Masa berlaku undangan
Masuk MVP
Tautan lama tidak bisa dipakai orang lain
Ringkasan harian dan tren kehadiran
Sudah tercakup
Ada di beranda Admin
Rencana dan laporan kerja harian
Setelah MVP
Modul baru di luar siklus absen sampai gaji
Perangkat QR di tempat kerja
Setelah MVP
Butuh perangkat tambahan di tiap lokasi
Absen hanya dari jaringan kantor
Setelah MVP
Pengaturan jaringan sulit bagi pemilik non-teknis
Pemantauan lokasi berkala
Tidak diambil
Aplikasi web tidak bisa mengirim lokasi saat tidak dibuka, dan menyangkut privasi karyawan
Face ID dan passkey
Tidak diambil
Menyimpan dan mencocokkan data wajah menambah risiko privasi dan kerumitan
Deteksi anomali dengan AI
Tidak diambil
Butuh layanan AI di luar server usaha
Billing dan batas paket
Tidak relevan
Aplikasi dipasang sendiri oleh tiap usaha
### Pertanyaan terbuka
Apa nama produknya?
Karyawan login dengan nomor HP atau email?
Apakah perlu periode gaji mingguan atau harian untuk pekerja harian?
Apakah absen tanpa lokasi boleh tercatat, atau harus diblokir?
Apakah impor karyawan dari spreadsheet masuk MVP?
Apakah pencadangan data dari menu Pengaturan masuk MVP?
Apa model bisnisnya: gratis, berbayar sekali, atau jasa pemasangan?
Apakah antarmuka berbahasa Inggris dibutuhkan?
### Urutan pembangunan
Fondasi: panduan setup, akun, dan data karyawan.
Kehadiran harian: absensi dengan selfie dan GPS, rekap, dan log aktivitas.
Pengajuan: cuti dan izin lebih dulu, lalu lembur dan reimbursement di atas alur yang sama.
Gaji: input manual, catatan pendamping, dan slip.
Pelengkap: dokumen dan kontrak, SP, pengumuman, dan jadwal shift.
Setiap tahap menghasilkan aplikasi yang sudah bisa dicoba pengguna nyata.
### Setelah MVP
Persetujuan berjenjang lewat atasan langsung.
Kasbon dan pinjaman karyawan.
Absen dengan QR dari perangkat di tempat kerja.
Absen hanya dari jaringan kantor.
Rencana dan laporan kerja harian karyawan.
Rotasi shift otomatis dan tukar shift.
Cuti setengah hari dan sisa cuti yang dibawa ke tahun berikutnya.
Pengajuan perubahan data oleh karyawan.
Templat surat SP.
Pemberitahuan lewat WhatsApp atau notifikasi HP.
## Adendum — 10 Desember 2026
Keputusan yang diambil setelah PRD ini ditulis. Bila bertentangan dengan bagian di atas, adendum ini yang berlaku.
- **Nama produk: HAILY.** Menjawab pertanyaan terbuka soal nama.
- **Login** memakai nomor HP *atau* email.
- **Antarmuka dua bahasa.** Bahasa Indonesia (bawaan) dan Inggris, dipilih per pengguna lewat menu akun. Menggantikan asumsi "antarmuka berbahasa Indonesia" saja.
- **Mode gelap.** Pilihan Terang / Gelap / Ikuti sistem per pengguna.
- **Ada APK Android selain web.** Menggantikan asumsi "tanpa aplikasi dari toko aplikasi". APK bisa diunduh dari server usaha sendiri. Tampilannya diperbarui otomatis saat server diperbarui, tanpa pasang ulang APK. Pengguna iPhone memakai web.
- **Pencadangan data dari menu Pengaturan masuk MVP.** Ada cadangan harian otomatis dan tombol unduh cadangan.
- **Akses dari internet lewat Cloudflare Tunnel** sebagai jalur yang direkomendasikan dan dipandu saat pemasangan.
- Rincian teknis ada di `docs/superpowers/specs/2026-12-10-haily-technical-design.md`.
## Adendum — 14 Desember 2026: fitur v1.1
Delapan fitur tambahan, diambil dari Horilla HR lalu dipangkas untuk UMKM. Desainnya ada di Figma, section "11 Fitur v1.1" (`98:8601`) pada page Trackly. Bila bertentangan dengan bagian di atas, adendum ini yang berlaku.

**Tidak diambil:** sisa cuti dibawa ke tahun berikutnya, kasbon, cuti setengah hari, cuti pengganti, periode larangan cuti, denda, daftar tugas karyawan baru, penutup absen otomatis, rekrutmen, penilaian kinerja, helpdesk, proyek, multi-perusahaan.

### 1. Kebijakan perusahaan
- Admin menulis kebijakan (judul, isi, lampiran opsional) untuk semua karyawan atau satu lokasi. Letaknya di menu Pengumuman, tab Kebijakan, sehingga menu samping tidak bertambah.
- Berbeda dari pengumuman: kebijakan berlaku terus dan bisa dibaca kapan saja dari Profil karyawan, bukan muncul lalu tenggelam di Beranda.
- Setiap perubahan isi menaikkan versi. Karyawan menekan "Saya sudah membaca". Admin melihat jumlah yang sudah mengonfirmasi versi terbaru dan siapa yang belum.
- Kebijakan baru atau yang diperbarui muncul sebagai notifikasi dan tanda "baru" di Profil.

### 2. Karyawan mengajukan perubahan data
- Dari Profil, karyawan mengajukan perubahan nomor HP, alamat, kontak darurat, atau rekening, dengan keterangan dan bukti opsional.
- Nama, jabatan, lokasi, status kerja, dan gaji hanya bisa diubah Admin.
- Masuk ke kotak masuk Pengajuan sebagai jenis "Data diri". Rincian menampilkan nilai lama → nilai baru.
- Setelah disetujui, profil langsung berganti. Nilai lama tetap tercatat di log aktivitas.
- Menggantikan butir "Pengajuan perubahan data oleh karyawan belum ada di MVP".

### 3. Pengingat akhir masa percobaan
- Data kerja punya isian opsional "Masa percobaan sampai".
- Beranda Admin menampilkan "Masa percobaan segera berakhir" mulai 14 hari sebelum tanggalnya, di daftar Perlu tindakan, sama seperti pengingat kontrak.
- Pengingat hilang setelah tanggalnya lewat atau isiannya dikosongkan. Aplikasi tidak mengubah status kerja secara otomatis.

### 4. Karyawan mengajukan koreksi absen
- Dari detail hari di Kehadiran, karyawan menekan "Ajukan koreksi absen", memilih absen masuk atau pulang, mengisi jam yang benar dan alasan, serta bukti opsional.
- Hanya untuk tanggal yang sudah lewat, paling jauh 7 hari ke belakang. Satu pengajuan per absen per hari.
- Masuk ke kotak masuk Pengajuan sebagai jenis "Koreksi absen". Rincian menampilkan yang tercatat dan yang diajukan.
- Setelah disetujui, jam itu tercatat dengan tanda "dikoreksi" (sama dengan koreksi oleh Admin) dan masuk log aktivitas. Absen hasil koreksi tidak punya selfie dan lokasi.

### 5. Hari libur (tanggal merah)
- Halaman baru di Pengaturan: Hari libur. Berisi daftar tanggal, nama, jenis (Nasional, Cuti bersama, Khusus usaha), dan sakelar "Usaha libur".
- Daftar libur nasional dan cuti bersama ikut terpasang bersama aplikasi dan diperbarui lewat pembaruan aplikasi, tanpa layanan luar. Tombol "Isi libur nasional <tahun>" menambahkan daftar tahun itu.
- Admin bisa menambah libur khusus usaha, untuk semua lokasi atau satu lokasi.
- Di hari libur dengan sakelar menyala, karyawan berstatus Libur: tidak dihitung Tidak hadir, tidak bisa ditandai Alfa, dan tidak memotong jatah cuti bila masuk rentang cuti. Karyawan yang tetap absen tercatat Hadir biasa.
- Sakelar dimatikan kalau usaha tetap buka di hari itu.

### 6. Proses keluar karyawan
- "Nonaktifkan" diganti dengan dialog "Proses keluar": hari terakhir kerja, alasan keluar (mengundurkan diri, kontrak selesai, diberhentikan, lainnya), dan daftar barang yang harus kembali.
- Akun tetap aktif sampai hari terakhir, lalu nonaktif otomatis keesokan harinya. Hari terakhir tetap masuk rekap dan periode gaji bulan itu.
- Barang yang belum kembali tetap tercatat dan muncul di Beranda Admin sampai ditandai kembali.
- Data, slip, dan riwayat tetap tersimpan, dan karyawan bisa diaktifkan lagi seperti sebelumnya.

### 7. Barang (inventaris, pencatatan saja)
- Tab baru "Barang" di profil karyawan: nama barang, kode atau catatan (ukuran, nomor seri), tanggal diserahkan, dan status Dipegang atau Dikembalikan dengan tanggalnya.
- Tidak ada stok gudang, harga, atau penyusutan.
- Karyawan melihat daftar barang yang dipegangnya di Profil.

### 8. Survei
- Menu Pengumuman, tab Survei. Admin membuat survei berisi pertanyaan tipe Pilihan, Isian singkat, atau Skala 1–5, masing-masing wajib atau boleh dilewati.
- Ditujukan ke semua karyawan atau satu lokasi. Nama penjawab bisa terlihat oleh Admin atau anonim. Survei anonim hanya menampilkan rekap, dan pilihan ini tidak bisa diubah setelah diterbitkan.
- Status: Draf, Berjalan, Selesai. Survei bisa ditutup manual atau otomatis pada tanggal yang diatur.
- Karyawan melihat kartu survei di Beranda HP sampai menjawab atau survei ditutup. Jawaban tidak bisa diubah setelah dikirim.
- Hasil: grafik batang untuk Pilihan dan Skala, rata-rata untuk Skala, daftar jawaban untuk Isian (kecuali anonim), daftar yang belum menjawab, dan unduhan spreadsheet.

### Dampak pada navigasi
- Menu samping Admin tetap tujuh. Kebijakan dan Survei menjadi tab di Pengumuman, Hari libur menjadi sub-menu Pengaturan, dan Barang menjadi tab di profil karyawan.
- Profil karyawan di HP mendapat baris Kebijakan perusahaan, Barang saya, dan tautan "Ajukan perubahan data".
- Jenis di kotak masuk Pengajuan bertambah dua: Koreksi absen dan Data diri.
