# Pemasangan HAILY

Panduan lengkap bergambar dan `install.sh` satu perintah menyusul di tahap M9.
Untuk sekarang:

1. Pasang Docker (Docker Desktop di Windows/Mac, atau Docker Engine di Linux).
2. Buat tunnel di Cloudflare Zero Trust → Networks → Tunnels, salin tokennya, dan
   arahkan Public Hostname ke `http://haily:8080`.
3. Di folder ini:
   ```bash
   cp .env.example .env   # lalu isi TUNNEL_TOKEN
   docker compose up -d
   ```
4. Buka domain Anda (HTTPS). Kamera dan GPS di HP hanya bekerja lewat HTTPS.

Data (database, foto, dokumen, cadangan) disimpan di volume Docker `haily-data`.

## Update

```bash
docker compose pull && docker compose up -d
```

Server membuat cadangan database otomatis sebelum menjalankan migrasi.

## Membangun image sendiri

Dari akar repositori:

```bash
docker buildx build -f deploy/Dockerfile --platform linux/amd64,linux/arm64 -t haily:dev .
```
