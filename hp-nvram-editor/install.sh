#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

rustup target add x86_64-unknown-uefi >/dev/null 2>&1 || true

cargo build --release
(
    cd uefi-helper
    cargo build --target x86_64-unknown-uefi --release
)

install_file() {
    local src="$1" dst="$2" mode="$3"
    if [[ $EUID -eq 0 ]]; then
        install -Dm"$mode" "$src" "$dst"
    else
        sudo install -Dm"$mode" "$src" "$dst"
    fi
}

install_file target/release/hp-nvram-editor /usr/local/bin/hp-nvram-editor 755
install_file uefi-helper/target/x86_64-unknown-uefi/release/hp-nvram-uefi.efi \
    /usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi 644

echo
echo "Instalado:"
echo "  /usr/local/bin/hp-nvram-editor"
echo "  /usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi"
echo
/usr/local/bin/hp-nvram-editor --verify
echo
echo "Ejecuta: hp-nvram-editor"
