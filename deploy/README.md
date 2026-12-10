# Pemasangan HAILY

Panduan lengkap: [docs/install-guide.md](../docs/install-guide.md).

Singkatnya:

```bash
curl -fsSL https://raw.githubusercontent.com/donnyridwan/haily/main/deploy/install.sh -o install.sh
sh install.sh            # pasang (menanyakan token Cloudflare Tunnel)
sh install.sh update     # versi terbaru
sh install.sh restore cadangan.zip
```

Isi folder ini:

- `docker-compose.yml` — `haily` + `cloudflared` (aktif bila `COMPOSE_PROFILES=tunnel`).
- `.env.example` — pengaturan (token tunnel, versi image, port LAN).
- `install.sh` — pasang, update, pulihkan cadangan, salin cadangan harian.
- `Dockerfile` — image multi-arsitektur (amd64 + arm64). APK Android dari CI ditaruh di `apk/`.

## Membangun image sendiri

Dari akar repositori:

```bash
docker buildx build -f deploy/Dockerfile --platform linux/amd64,linux/arm64 -t haily:dev .
```
