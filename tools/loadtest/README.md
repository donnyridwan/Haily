# Uji beban absen

`clockin.mjs` membuat usaha baru berisi N karyawan, lalu semuanya absen masuk
(selfie JPEG 540×720 + GPS) dan mencatat waktu respons.

```bash
cd server && cargo build --release
D=$(mktemp -d); MALLOC_ARENA_MAX=2 HAILY_DATA_DIR=$D HAILY_PORT=8190 taskset -c 0 ./target/release/haily &
node ../tools/loadtest/clockin.mjs --base http://127.0.0.1:8190 --n 100 --seconds 300
```

Target (rancangan teknis §6): 100 absen dalam 5 menit, p95 < 1 detik di server minimum (1 core, 1 GB).

## Hasil 2026-12-10 (server dibatasi 1 core dengan `taskset`)

| Skenario | p50 | p95 | maks | RAM (RSS) |
|---|---|---|---|---|
| Diam (idle) | – | – | – | 10 MB |
| 100 absen dalam 60 detik (5× lebih rapat dari target) | 17 ms | 27 ms | 34 ms | 38 MB |
| 100 absen serentak dalam 1 detik (kasus terburuk) | 697 ms | 1197 ms | 1278 ms | 76 MB |

Pemrosesan foto dibatasi satu per core (minimal 2) supaya lonjakan absen antre sebentar
alih-alih menahan 100 foto di memori (sebelumnya RSS 410 MB pada skenario serentak).
