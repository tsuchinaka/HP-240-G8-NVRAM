# HP 240 G8 · NVRAM Editor

Editor en **Rust + GPUI** específico para este portátil:

- **HP 240 G8 Notebook PC** / HP 246 G8
- Placa **8819** (HEDWIG02, 6050A3285801)
- BIOS **AMI F.30** (BID 08819)
- 21 variables de setup AMI/HP
- 3.981 ajustes catalogados con sus opciones, rangos y valores actuales.

> **Importante:** HP bloquea la escritura **desde el SO** de `Setup`, `CpuSetup`, `SaSetup`, `PchSetup`, `ALCSetup`, etc. (`EPERM`). Solo `Timeout` y `PlatformLang` aceptan escritura por efivarfs. Para escribir las variables HP, la app instala un **helper UEFI** y lo ejecuta una vez al reiniciar, antes de `ExitBootServices`, que es el mismo contexto que usa `setup_var`. También puedes guardar los cambios en una imagen `08819_mod.bin`.

## Requisitos

- **Linux**: `efivarfs` montado en `/sys/firmware/efi/efivars` y sesión Wayland.
- **macOS**: hackintosh arrancado con OpenCore. Ver [macOS](#macos-hackintosh).
- Rust 1.99+ para compilar.
- La imagen original `08819.bin` (16 MiB) en `~/Documents/HP/` o en el directorio actual; solo hace falta para la opción B. También puedes indicarla con:
  ```bash
  HP_NVRAM_IMAGE=/ruta/08819.bin hp-nvram-editor
  ```

## Compilar y ejecutar

```bash
cargo build --release
./target/release/hp-nvram-editor --verify
./target/release/hp-nvram-editor
```

Opcionalmente instala una copia en `/usr/local/bin`:

```bash
./install.sh
hp-nvram-editor
```

## Cómo funciona

1. Lee las 21 variables vivas desde efivarfs.
2. Muestra los formularios agrupados por tema, con búsqueda y un filtro para ver solo lo que difiere de fábrica. El panel derecho reúne la ayuda, los valores y las opciones del ajuste elegido.
3. Los cambios se mantienen en memoria hasta que elijas:
   - **Revisar cambios → Aplicar al reiniciar** (en Linux): instala `editor.efi` + `patch.bin` en `/boot/EFI/hp-nvram/`, crea una entrada de arranque `HP NVRAM Apply` y deja `BootNext` apuntando a ella. Al reiniciar, el helper aplica las variables completas con `SetVariable` y reinicia. El helper restaura `BootOrder` para no repetirse.
   - **Revisar cambios → Guardar como imagen**: copia `08819.bin` a `08819_mod.bin` y escribe los cuerpos NVAR modificados. El FFS usa checksum fijo (`Attributes = 0x00`), así que los checksums siguen siendo válidos (`65h`/`AAh`); verificado con UEFITool NE. La firma `08819.sig` deja de cubrir la imagen; no la flashes con HP Update.
4. Solo se escriben los ajustes que hayas modificado; el resto conserva sus valores.
5. El resultado de la aplicación UEFI queda en `/boot/EFI/hp-nvram/result.txt`; la app puede mostrarlo con **Log UEFI** (pide autenticación con pkexec).

## Aplicar los cambios

### Opción A: helper UEFI (recomendada para NVRAM directa)

- Pulsa **Revisar cambios** y luego **Aplicar al reiniciar**. La app pide autenticación (pkexec), instala el helper y programa `BootNext`.
- Reinicia. El helper se ejecuta una vez, aplica las variables con `SetVariable` y reinicia.
- El resultado se escribe en `/boot/EFI/hp-nvram/result.txt`; pulsa **Log UEFI** para verlo.
- Si el firmware también bloquea `SetVariable` en contexto de arranque, el log mostrará el error; en ese caso usa la Opción B.
- Para cancelar antes de reiniciar: `sudo efibootmgr -N`.

### Opción B: imagen modificada

1. Pulsa **Revisar cambios** y luego **Guardar como imagen** para obtener `08819_mod.bin`.
2. Flashea la imagen completa con un programador SPI (CH341A, etc.) o con un método que no valide la firma de HP.
3. Haz un reset de NVRAM/CMOS para que la BIOS cargue los defaults modificados.

## macOS (hackintosh)

La lectura no necesita root. Las diferencias con Linux son:

| | Linux | macOS |
|---|---|---|
| Lectura | efivarfs | `nvram` (los atributos salen del catálogo) |
| Identificación | DMI | Subsistema PCI `103c:8819` y huella de `StdDefaults`/`SetupDefault` |
| Autenticación | pkexec | Diálogo de administrador de macOS |
| Lanzar el helper | `BootNext` | Herramienta en el selector de OpenCore |

OpenCore falsea el SMBIOS, por lo que macOS no puede leer la versión del BIOS. La huella confirma que los valores de fábrica son los de F.30, pero **comprueba la versión en BIOS Setup (F10)** antes de aplicar cambios. Si la huella no coincide, la app se bloquea.

### Configurar OpenCore (una sola vez)

Después de `install.sh`, ejecuta:

```bash
sudo ./setup-opencore.sh
```

Añade la entrada a `Misc > Tools`, copia el helper y guarda una copia de `config.plist` en `EFI/OC`. Si fuera a cambiar algo más, se detiene. La app nunca modifica `config.plist`. Para hacerlo a mano, añade:

```xml
<dict>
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
</dict>
```

`RealPath` es obligatorio: el helper lee `patch.bin` del mismo ESP. Requiere `Vault=Optional`.

### Aplicar

1. Pulsa **Revisar cambios**, luego **Aplicar al reiniciar**, y autentícate. La app copia el helper a `EFI/OC/Tools/HpNvramApply.efi` y el parche a `EFI/hp-nvram/patch.bin`.
2. Reinicia y elige **HP NVRAM Apply** en el selector (pulsa Espacio si no aparece).
3. El helper aplica el parche, lo borra y reinicia. Consulta el resultado con **Log UEFI**.

Al volver a macOS, la app compara la NVRAM con lo programado y quita el aviso si los cambios se aplicaron. Mientras no elijas la herramienta, el parche sigue pendiente; puedes cancelarlo desde la app. No hagas otros cambios de BIOS mientras tanto: el parche escribe las variables completas.

### Compilar

MacPorts y Homebrew no incluyen el target `x86_64-unknown-uefi`. `install.sh` usa rustup si está disponible o, si no, un `hp-nvram-uefi.efi` ya compilado en `uefi-helper/target/`.

No están disponibles en macOS la versión y el estado del ME ni los atributos de `hp-bioscfg`.

## Firmware / Absolute / Intel ME

La app incluye una vista **Firmware / Absolute** (y el comando `hp-nvram-editor --firmware`) que muestra:

- **Intel ME/CSME**: presencia, versión y estado.
- **AMT**: `Manageability Features State` y `AMT BIOS Features` leídos de `MeSetupStorage`/`MeSetup`.
- **Absolute/Computrace**: si el módulo está presente en la BIOS, versión detectada (V90.919) y firma de Absolute Software Corp.
- **Estado de activación**: solo si `hp-bioscfg` expone un atributo válido; en este modelo la interfaz Linux devuelve atributos vacíos, así que se indica que hay que comprobarlo en **BIOS Setup → Security → Absolute Persistence Module** o con HP BCU.
- Atributos HP expuestos por `hp-bioscfg`, si los hay.

Absolute/Computrace **no está en el catálogo NVAR** de esta app: no hay un offset editable fiable en este modelo. La vista es informativa y no modifica nada.

## Seguridad

- Solo se editan las 21 variables del catálogo; no toca `BootOrder`, claves Secure Boot, `PK`, `KEK`, `db`, etc.
- El catálogo y los offsets están embebidos y validados contra el modelo/placa/BIOS.
- Aun así, modificar una BIOS puede dejar el equipo sin arrancar. Ten siempre:
  - La imagen original `08819.bin`.
  - Una copia de la flash completa del portátil.
  - Un programador SPI o un método de recuperación.
- Los ajustes marcados como `(sin nombre)` son campos internos del blob de setup; evita tocarlos salvo que sepas exactamente qué hacen.

## Teclado

- `⌘F` / `Ctrl+F`: buscar. `Esc`: borrar la búsqueda o cerrar el diálogo.
- `↑` / `↓`: recorrer la lista o, en un campo numérico, cambiar el valor.
- `Intro`: aceptar el valor escrito. Nunca aplica cambios a la NVRAM.

## Estructura

- `src/main.rs` — arranque, bindings de teclado y modos `--verify`/`--apply`.
- `src/app.rs` — estado, edición, perfiles y aplicación de cambios.
- `src/app/view.rs` / `src/app/theme.rs` — dibujo de la ventana y colores. Las listas solo construyen las filas visibles.
- `src/index.rs` — índice de búsqueda, formularios y grupos; se calcula una vez al arrancar.
- `src/model.rs` — catálogo, lectura de la NVRAM y validación lógica.
- `src/macos.rs` — NVRAM, identificación del equipo, partición EFI y OpenCore en macOS.
- `src/uefi_install.rs` / `src/uefi_install_macos.rs` — instalación del helper en cada sistema.
- `src/image.rs` — parser del store NVAR y escritura de la imagen modificada.
- `src/text_input.rs` — campo de texto basado en el ejemplo oficial de GPUI.
- `assets/catalog.json` — catálogo específico de este BIOS.

## Limitaciones

- No edita la NVRAM viva de las variables HP; el firmware lo impide.
- No implementa historial de deshacer global; cada ajuste tiene un botón **Deshacer** para volver al valor leído al arrancar.
- Los strings se editan como UTF-16LE y se rellenan con ceros.
- **DVMT Pre-Allocated** muestra, además de las 21 opciones del menú HP (hasta 160M y el rango 4–60M), los tamaños que el registro GGC de Tiger Lake acepta y HP no lista: 192M–1024M en pasos de 32M, más 1536M y 2048M. Van marcados como `extra`. Reservan RAM fija; por encima de 512M el equipo puede no arrancar. Si pasa, vuelve a 128M o 160M. **Aperture Size** añade 2048MB (valor 15), que la ayuda del IFR nombra pero el menú no ofrece.
- La aplicación no recarga automáticamente si otro programa modifica la NVRAM; usa **Recargar**.
- `--apply` existe para variables estándar escribibles (`Timeout`, `PlatformLang`), pero no se usa desde la GUI.
