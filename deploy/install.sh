#!/bin/sh
# HAILY installer.
#
#   curl -fsSL https://raw.githubusercontent.com/donnyridwan/haily/main/deploy/install.sh | sh
#   ./install.sh               pasang atau ubah pengaturan
#   ./install.sh update        ambil versi terbaru dan jalankan ulang
#   ./install.sh restore FILE  pulihkan cadangan (.zip dari Pengaturan → Cadangan)
#   ./install.sh backups       salin cadangan harian dari server ke folder ./haily-backups
#
# Folder pemasangan: $HAILY_DIR (bawaan: ~/haily).
set -eu

REPO_RAW="https://raw.githubusercontent.com/donnyridwan/haily/main/deploy"
DIR="${HAILY_DIR:-$HOME/haily}"

say() { printf '%s\n' "$*"; }
die() { printf 'Gagal: %s\n' "$*" >&2; exit 1; }

check_docker() {
	command -v docker >/dev/null 2>&1 || die "Docker belum terpasang. Pasang dulu: https://docs.docker.com/engine/install/"
	docker info >/dev/null 2>&1 || die "Docker tidak berjalan atau user ini tidak punya akses (coba: sudo usermod -aG docker \$USER, lalu login ulang)."
	docker compose version >/dev/null 2>&1 || die "Docker Compose v2 tidak ditemukan (perintah 'docker compose')."
}

fetch() { # fetch NAME: ambil dari folder skrip bila ada, kalau tidak dari GitHub
	here="$(cd "$(dirname "$0")" 2>/dev/null && pwd || echo)"
	if [ -n "$here" ] && [ -f "$here/$1" ] && [ "$here" != "$DIR" ]; then
		cp "$here/$1" "$DIR/$1"
	elif [ ! -f "$DIR/$1" ]; then
		curl -fsSL "$REPO_RAW/$1" -o "$DIR/$1" || die "tidak bisa mengunduh $1"
	fi
}

set_env() { # set_env KEY VALUE (ganti baris KEY= di .env)
	tmp="$DIR/.env.tmp"
	grep -v "^$1=" "$DIR/.env" > "$tmp" || true
	printf '%s=%s\n' "$1" "$2" >> "$tmp"
	mv "$tmp" "$DIR/.env"
	chmod 600 "$DIR/.env"
}

wait_healthy() {
	say "Menunggu HAILY siap..."
	i=0
	while [ $i -lt 60 ]; do
		state="$(docker compose ps --format '{{.Health}}' haily 2>/dev/null || true)"
		[ "$state" = "healthy" ] && return 0
		i=$((i + 1))
		sleep 2
	done
	say "HAILY belum sehat setelah 2 menit. Lihat log: docker compose logs haily"
	return 1
}

lan_ip() {
	hostname -I 2>/dev/null | awk '{print $1}' || true
}

install() {
	check_docker
	mkdir -p "$DIR"
	cd "$DIR"
	fetch docker-compose.yml
	[ -f .env ] || { fetch .env.example; cp .env.example .env; chmod 600 .env; }

	say ""
	say "== Cloudflare Tunnel (akses HTTPS dari internet) =="
	say "Kamera dan GPS di HP hanya bekerja lewat HTTPS. Buat tunnel di"
	say "Cloudflare Zero Trust → Networks → Tunnels, arahkan Public Hostname ke http://haily:8080,"
	say "lalu tempel tokennya di sini. Kosongkan untuk akses jaringan lokal saja."
	printf 'Token tunnel: '
	read -r token < /dev/tty || token=""
	if [ -n "$token" ]; then
		set_env TUNNEL_TOKEN "$token"
		set_env COMPOSE_PROFILES tunnel
	elif ! grep -q '^TUNNEL_TOKEN=..*' .env; then
		set_env COMPOSE_PROFILES ""
	fi
	# With a tunnel, plain HTTP stays on this machine; without one it serves the LAN.
	if grep -q '^COMPOSE_PROFILES=tunnel' .env; then
		set_env HAILY_BIND 127.0.0.1
	else
		set_env HAILY_BIND 0.0.0.0
	fi

	docker compose pull
	docker compose up -d
	wait_healthy || true
	port="$(grep '^HAILY_PORT=' .env | cut -d= -f2)"
	say ""
	say "HAILY berjalan."
	if grep -q '^HAILY_BIND=127.0.0.1' .env; then
		say "  Server ini     : http://localhost:${port:-8080}"
	else
		say "  Jaringan lokal : http://$(lan_ip):${port:-8080}"
	fi
	grep -q '^COMPOSE_PROFILES=tunnel' .env && say "  Internet       : alamat Public Hostname tunnel Anda (HTTPS)"
	say "Buka salah satu alamat di atas untuk memulai panduan setup."
	say "Folder pemasangan: $DIR"
}

update() {
	check_docker
	cd "$DIR"
	docker compose pull
	docker compose up -d
	wait_healthy || true
	say "Selesai. Database dicadangkan otomatis sebelum migrasi."
}

restore() {
	[ $# -ge 1 ] || die "pakai: ./install.sh restore FILE.zip"
	file="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
	[ -f "$file" ] || die "file tidak ditemukan: $1"
	check_docker
	cd "$DIR"
	say "Ini akan mengganti data HAILY sekarang dengan isi $file."
	say "Database lama tetap disimpan di backups/pre-restore-*.db."
	printf 'Lanjutkan? [y/N] '
	read -r ok < /dev/tty || ok=""
	[ "$ok" = "y" ] || [ "$ok" = "Y" ] || die "dibatalkan"
	docker compose stop haily
	docker compose run --rm --no-deps -v "$file:/restore.zip:ro" haily restore /restore.zip
	docker compose up -d
	wait_healthy || true
	say "Pemulihan selesai."
}

backups() {
	check_docker
	cd "$DIR"
	mkdir -p haily-backups
	docker compose cp haily:/data/backups/. haily-backups/
	say "Cadangan harian disalin ke $DIR/haily-backups"
}

case "${1:-install}" in
	install) install ;;
	update) update ;;
	restore) shift; restore "$@" ;;
	backups) backups ;;
	*) die "perintah tidak dikenal: $1 (install | update | restore FILE | backups)" ;;
esac
