#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

UEFI_TARGET=x86_64-unknown-uefi
HELPER="uefi-helper/target/$UEFI_TARGET/release/hp-nvram-uefi.efi"

rustup target add "$UEFI_TARGET" >/dev/null 2>&1 || true

cargo build --release

# El Rust de MacPorts/Homebrew no incluye el target UEFI. En ese caso se acepta
# un helper ya compilado (por ejemplo en Linux) si es posterior a su código.
if compgen -G "$(rustc --print sysroot)/lib/rustlib/$UEFI_TARGET/lib/libcore-*" >/dev/null; then
    (
        cd uefi-helper
        cargo build --target "$UEFI_TARGET" --release
    )
elif [[ -f "$HELPER" && "$HELPER" -nt uefi-helper/src/main.rs ]]; then
    echo "Sin target $UEFI_TARGET: se usa el helper ya compilado ($HELPER)."
else
    echo "ERROR: falta el target $UEFI_TARGET y no hay un helper compilado actual." >&2
    echo "Instala Rust con rustup, o compila uefi-helper en Linux y cópialo a:" >&2
    echo "  $PWD/$HELPER" >&2
    exit 1
fi

install_file() {
    local src="$1" dst="$2" mode="$3"
    local run=()
    [[ $EUID -eq 0 ]] || run=(sudo)
    ${run[@]+"${run[@]}"} mkdir -p "$(dirname "$dst")"
    ${run[@]+"${run[@]}"} install -m "$mode" "$src" "$dst"
}

install_file target/release/hp-nvram-editor /usr/local/bin/hp-nvram-editor 755
install_file "$HELPER" /usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi 644
if [[ $(uname) == Darwin ]]; then
    install_file setup-opencore.sh /usr/local/lib/hp-nvram-editor/setup-opencore.sh 755
fi

echo
echo "Instalado:"
echo "  /usr/local/bin/hp-nvram-editor"
echo "  /usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi"
echo
/usr/local/bin/hp-nvram-editor --verify
echo
echo "Ejecuta: hp-nvram-editor"
