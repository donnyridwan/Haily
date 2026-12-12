# Panduan pemasangan HAILY

Panduan ini untuk pemilik usaha yang memasang HAILY di komputer sendiri (mini PC,
laptop bekas, Raspberry Pi) atau VPS. Waktu: sekitar 20 menit.

## Yang dibutuhkan

| | Minimum | Disarankan |
|---|---|---|
| Prosesor | 1 core | 2 core |
| RAM | 1 GB | 2 GB |
| Disk | 10 GB | 20–40 GB SSD |
| Sistem | Linux (amd64 atau arm64), Windows/Mac dengan Docker Desktop | Linux |

Ditambah:

- Koneksi internet yang menyala selama jam kerja.
- Domain (mis. `tokomajujaya.id`) yang dikelola di Cloudflare (gratis), supaya HAILY bisa
  dibuka dengan HTTPS dari HP karyawan. Tanpa HTTPS, kamera dan GPS di HP tidak bisa dipakai.

## 1. Pasang Docker

- **Linux (Ubuntu/Debian):**
  ```bash
  curl -fsSL https://get.docker.com | sh
  sudo usermod -aG docker $USER
  ```
  Keluar lalu masuk lagi ke terminal supaya grup `docker` berlaku.
- **Windows / Mac:** pasang [Docker Desktop](https://www.docker.com/products/docker-desktop/), lalu jalankan.

Cek dengan `docker compose version`.

<a id="https"></a>
## 2. Buat Cloudflare Tunnel (HTTPS)

Tunnel membuat HAILY bisa dibuka dari internet lewat HTTPS tanpa membuka port di router.

1. Masuk ke [dash.cloudflare.com](https://dash.cloudflare.com) → **Zero Trust** → **Networks** → **Tunnels**.
2. **Create a tunnel** → pilih **Cloudflared** → beri nama, mis. `haily`.
3. Di langkah *Install connector*, pilih **Docker** dan salin **token** (teks panjang setelah `--token`).
   Jangan jalankan perintah dari Cloudflare; `install.sh` yang akan menjalankannya.
4. Di tab **Public Hostname**, tambahkan:
   - Subdomain: `hris` (bebas), Domain: domain Anda
   - Service: `HTTP` → `haily:8080`
5. Simpan. Alamat HAILY Anda: `https://hris.<domain-anda>`.

## 3. Jalankan installer

```bash
curl -fsSL https://raw.githubusercontent.com/donnyridwan/haily/main/deploy/install.sh -o install.sh
sh install.sh
```

Installer akan:

1. memeriksa Docker,
2. menanyakan token tunnel (tempel token dari langkah 2; kosongkan bila hanya untuk jaringan lokal).
   Dengan tunnel, port 8080 hanya bisa dibuka dari komputer server itu sendiri, supaya tidak ada
   akses HTTP tanpa enkripsi dari internet. Buka HAILY lewat alamat tunnel,
3. menulis pengaturan ke `~/haily/.env`,
4. mengunduh dan menjalankan HAILY,
5. menampilkan alamat untuk membuka panduan setup.

## 4. Setup usaha di browser

Buka `https://hris.<domain-anda>` dari laptop. Panduan setup 6 langkah muncul:

1. **Usaha** — nama, logo, zona waktu (WIB/WITA/WIT). Jam absen selalu memakai jam server sesuai zona ini.
2. **Akun Admin** — nama, nomor HP atau email, kata sandi. Nyalakan "Saya juga karyawan" bila Anda ikut absen.
3. **Lokasi** — titik dan radius absen. Tekan "Pakai lokasi saya sekarang" saat berada di toko/kantor.
4. **Jam kerja** — hari kerja, jam masuk–pulang, toleransi terlambat.
5. **Cuti** — jatah cuti tahunan dan jenis izin.
6. **Karyawan** — tambahkan karyawan; setiap karyawan mendapat tautan undangan.

Langkah 3–6 boleh dilewati dan diatur nanti dari Beranda.

![Langkah setup usaha](images/setup-1.png)

## 5. Undang karyawan

Untuk setiap karyawan, HAILY membuat **tautan undangan** (berlaku 7 hari). Kirim lewat WhatsApp.
Karyawan membuka tautan di HP, membuat kata sandi, lalu bisa langsung absen dari browser —
atau mengunduh aplikasi Android dari halaman undangan yang sama, membukanya, dan menempel tautan undangan.

Lupa kata sandi? Admin membuat **tautan atur ulang** dari profil karyawan. Tidak ada email atau SMS.

## Sehari-hari

| Perlu | Caranya |
|---|---|
| Update ke versi terbaru | `sh ~/haily/install.sh update` (atau `docker compose pull && docker compose up -d` di `~/haily`). Database dicadangkan otomatis sebelum migrasi. Pengaturan → Cadangan & pembaruan menampilkan bila ada versi baru. |
| Unduh cadangan | Pengaturan → Cadangan & pembaruan → Unduh cadangan (zip berisi database dan dokumen, foto absen opsional). Cadangan harian otomatis disimpan 7 hari. |
| Salin cadangan harian ke komputer | `sh ~/haily/install.sh backups` |
| Memulihkan cadangan | `sh ~/haily/install.sh restore cadangan.zip` — data sekarang diganti; database lama tetap disimpan di `backups/pre-restore-*.db`. |
| Pindah server | Unduh cadangan di server lama, pasang HAILY di server baru, lalu jalankan `restore`. |
| Lihat log | `cd ~/haily && docker compose logs -f haily` |

## Data dan privasi

- Semua data (database, foto absen, dokumen) tersimpan di volume Docker `haily-data` di komputer Anda.
  HAILY tidak mengirim data ke layanan lain. Pemeriksaan versi baru hanya membaca daftar rilis publik di GitHub.
- Foto selfie absen otomatis dihapus setelah masa simpan (bawaan 90 hari, bisa diubah di Pengaturan → Aturan absen).

## Masalah umum

- **Kamera/GPS tidak jalan di HP** — pastikan HAILY dibuka lewat `https://`. Lewat `http://192.168…` kamera diblokir browser.
- **"Tidak bisa menghubungi server"** — cek komputer server menyala dan `docker compose ps` menunjukkan `haily` sehat (healthy).
- **Tunnel tidak tersambung** — cek token di `~/haily/.env` dan baris `COMPOSE_PROFILES=tunnel`, lalu `docker compose up -d`.
