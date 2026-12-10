# HAILY — aplikasi Android

Cangkang Capacitor di sekitar build web yang sama (`../web/build`). Dibangun di tahap **M8**
(lihat [rancangan teknis](../docs/superpowers/specs/2026-12-10-haily-technical-design.md) §4.8).

Rencana isi folder ini:

- `capacitor.config.json` — nama paket `id.haily.app`, sumber web `../web/build`.
- `android/` — proyek Android hasil `npx cap add android` (dibuat di M8).
- Plugin kecil Kotlin untuk deteksi GPS palsu (mock location).
- `@capgo/capacitor-updater` mode manual: paket tampilan diunduh dari server usaha
  masing-masing (`manifest.json` berisi `version`, `sha256`, `min_apk_version`), jadi
  tampilan di HP selalu cocok dengan versi server tanpa pasang ulang APK.

APK dibangun di GitHub Actions (keystore dari secrets), dilampirkan ke rilis, dan ikut
di dalam image Docker supaya karyawan bisa mengunduhnya dari server usaha.
