#!/bin/bash
# Añade «HP NVRAM Apply» a Misc > Tools de OpenCore en macOS (una sola vez).
#
#   sudo ./setup-opencore.sh              busca la partición EFI interna
#   ./setup-opencore.sh /ruta/a/EFI/OC    trabaja sobre una carpeta concreta
#
# Guarda una copia de config.plist y comprueba que lo único que cambia es la
# entrada nueva antes de sustituirlo. No aplica ningún ajuste a la NVRAM.
set -euo pipefail

TOOL=HpNvramApply.efi
HELPER=/usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi
BUDDY=/usr/libexec/PlistBuddy
WORK=$(mktemp -d)
MOUNTED=()

cleanup() {
    rm -rf "$WORK"
    local dev
    for dev in ${MOUNTED[@]+"${MOUNTED[@]}"}; do
        diskutil unmount "$dev" >/dev/null || true
    done
}
trap cleanup EXIT

fail() {
    echo "ERROR: $*" >&2
    exit 1
}

mount_point() {
    diskutil info -plist "$1" | plutil -extract MountPoint raw -o - - 2>/dev/null || true
}

find_opencore() {
    [[ $EUID -eq 0 ]] || fail "ejecútalo con sudo para montar la partición EFI"
    local dev mount found=()
    for dev in $(diskutil list internal | awk '$2 == "EFI" { print $NF }'); do
        mount=$(mount_point "$dev")
        if [[ -z $mount ]]; then
            diskutil mount "$dev" >/dev/null || fail "no se pudo montar $dev"
            MOUNTED+=("$dev")
            mount=$(mount_point "$dev")
        fi
        [[ -f $mount/EFI/OC/config.plist ]] && found+=("$mount/EFI/OC")
    done
    [[ ${#found[@]} -eq 1 ]] ||
        fail "se esperaba una partición EFI interna con OpenCore y hay ${#found[@]}"
    OC=${found[0]}
}

# Posición de la herramienta en Misc > Tools, o nada si no está.
tool_index() {
    local i=0 path
    while path=$("$BUDDY" -c "Print :Misc:Tools:$i:Path" "$1" 2>/dev/null); do
        if [[ $path == "$TOOL" ]]; then
            echo "$i"
            return
        fi
        i=$((i + 1))
    done
}

if [[ $# -gt 0 ]]; then OC=$1; else find_opencore; fi
CONFIG=$OC/config.plist

[[ -f $CONFIG ]] || fail "no existe $CONFIG"
[[ -f $HELPER ]] || fail "no existe $HELPER; ejecuta antes install.sh"
plutil -lint -s "$CONFIG" || fail "config.plist no es válido"
vault=$("$BUDDY" -c "Print :Misc:Security:Vault" "$CONFIG" 2>/dev/null || true)
[[ $vault == Optional ]] || fail "OpenCore usa Vault=$vault; se necesita Optional"

if [[ -n $(tool_index "$CONFIG") ]]; then
    echo "La entrada $TOOL ya existe; no se ha cambiado nada."
    exit 0
fi

new=$WORK/config.plist
cat "$CONFIG" >"$new"
count=$(plutil -extract Misc.Tools raw -o - "$new") || fail "config.plist no tiene Misc > Tools"
plutil -insert "Misc.Tools.$count" -xml '<dict>
    <key>Arguments</key><string></string>
    <key>Auxiliary</key><true/>
    <key>Comment</key><string>HP NVRAM Apply</string>
    <key>Enabled</key><true/>
    <key>Flavour</key><string>Auto</string>
    <key>FullNvramAccess</key><false/>
    <key>Name</key><string>HP NVRAM Apply</string>
    <key>Path</key><string>HpNvramApply.efi</string>
    <key>RealPath</key><true/>
    <key>TextMode</key><false/>
</dict>' "$new"

# Sin la entrada nueva, el resultado debe ser idéntico al original.
index=$(tool_index "$new")
[[ -n $index ]] || fail "no se pudo añadir la entrada"
cat "$new" >"$WORK/check.plist"
plutil -remove "Misc.Tools.$index" "$WORK/check.plist"
plutil -convert xml1 -o "$WORK/a.xml" "$CONFIG"
plutil -convert xml1 -o "$WORK/b.xml" "$WORK/check.plist"
cmp -s "$WORK/a.xml" "$WORK/b.xml" || fail "la edición alteraría otras partes de config.plist"

backup=$OC/config.antes-de-hpnvram.$(date +%Y%m%d-%H%M%S).plist
cat "$CONFIG" >"$backup"
cmp -s "$CONFIG" "$backup" || fail "la copia de seguridad no coincide"

mkdir -p "$OC/Tools"
cat "$HELPER" >"$OC/Tools/$TOOL"
cmp -s "$HELPER" "$OC/Tools/$TOOL" || fail "el helper no se copió bien"

cat "$new" >"$CONFIG.tmp"
cmp -s "$new" "$CONFIG.tmp" || fail "config.plist no se copió bien"
mv "$CONFIG.tmp" "$CONFIG"
sync

echo "Listo: «HP NVRAM Apply» aparecerá en el selector de OpenCore."
echo "Copia de seguridad: EFI/OC/$(basename "$backup")"
