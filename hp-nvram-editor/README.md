# HP 240 G8 · NVRAM Editor

Editor en **Rust + GPUI** específico para este portátil:

- **HP 240 G8 Notebook PC** / HP 246 G8
- Placa **8819** (HEDWIG02, 6050A3285801)
- BIOS **AMI F.30** (BID 08819)
- 21 variables de setup AMI/HP
- 3.981 ajustes catalogados con sus opciones, rangos y valores actuales.

> **Importante:** HP bloquea la escritura **desde el SO** de `Setup`, `CpuSetup`, `SaSetup`, `PchSetup`, `ALCSetup`, etc. (`EPERM`). Solo `Timeout` y `PlatformLang` aceptan escritura por efivarfs. Para escribir las variables HP, la app instala un **helper UEFI** y lo ejecuta una vez al reiniciar, antes de `ExitBootServices`, que es el mismo contexto que usa `setup_var`. También puedes guardar los cambios en una imagen `08819_mod.bin`.

## Requisitos

- Linux con `efivarfs` montado en `/sys/firmware/efi/efivars` para leer los valores vivos.
- Sesión Wayland (GPUI 0.2.2 con backend Wayland).
- Rust 1.99+ para compilar.
- La imagen original `08819.bin` (16 MiB) en `/home/tsu/Documents/HP/` o en el directorio actual. También puedes indicarla con:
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
2. Muestra los ajustes agrupados por formulario/submenú, con búsqueda y filtros por categoría.
3. Los cambios se mantienen en memoria hasta que elijas:
   - **Aplicar en NVRAM**: instala `editor.efi` + `patch.bin` en `/boot/EFI/hp-nvram/`, crea una entrada de arranque `HP NVRAM Apply` y deja `BootNext` apuntando a ella. Al reiniciar, el helper aplica las variables completas con `SetVariable` y reinicia. El helper restaura `BootOrder` para no repetirse.
   - **Guardar imagen**: copia `08819.bin` a `08819_mod.bin` y escribe los cuerpos NVAR modificados. El FFS usa checksum fijo (`Attributes = 0x00`), así que los checksums siguen siendo válidos (`65h`/`AAh`); verificado con UEFITool NE. La firma `08819.sig` deja de cubrir la imagen; no la flashes con HP Update.
4. Solo se escriben los ajustes que hayas modificado; el resto conserva sus valores.
5. El resultado de la aplicación UEFI queda en `/boot/EFI/hp-nvram/result.txt`; la app puede mostrarlo con **Log UEFI** (pide autenticación con pkexec).

## Aplicar los cambios

### Opción A: helper UEFI (recomendada para NVRAM directa)

- Pulsa **Aplicar en NVRAM**. La app pide autenticación (pkexec), instala el helper y programa `BootNext`.
- Reinicia. El helper se ejecuta una vez, aplica las variables con `SetVariable` y reinicia.
- El resultado se escribe en `/boot/EFI/hp-nvram/result.txt`; pulsa **Log UEFI** para verlo.
- Si el firmware también bloquea `SetVariable` en contexto de arranque, el log mostrará el error; en ese caso usa la Opción B.
- Para cancelar antes de reiniciar: `sudo efibootmgr -N`.

### Opción B: imagen modificada

1. Pulsa **Guardar imagen** y obtén `08819_mod.bin`.
2. Flashea la imagen completa con un programador SPI (CH341A, etc.) o con un método que no valide la firma de HP.
3. Haz un reset de NVRAM/CMOS para que la BIOS cargue los defaults modificados.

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

## Estructura

- `src/main.rs` — arranque, bindings de teclado y modos `--verify`/`--apply`.
- `src/app.rs` — interfaz GPUI, navegación, edición y guardado de imagen.
- `src/model.rs` — catálogo, lectura de efivarfs y validación lógica.
- `src/image.rs` — parser del store NVAR y escritura de la imagen modificada.
- `src/text_input.rs` — campo de texto basado en el ejemplo oficial de GPUI.
- `assets/catalog.json` — catálogo específico de este BIOS.

## Limitaciones

- No edita la NVRAM viva de las variables HP; el firmware lo impide.
- No implementa historial de deshacer global; cada ajuste tiene un botón `↶` para volver al valor leído al arrancar.
- Los strings se editan como UTF-16LE y se rellenan con ceros.
- **DVMT Pre-Allocated** muestra, además de las 21 opciones del menú HP (hasta 160M y el rango 4–60M), los tamaños que el registro GGC de Tiger Lake acepta y HP no lista: 192M–1024M en pasos de 32M, más 1536M y 2048M. Van marcados como `extra`. Reservan RAM fija; por encima de 512M el equipo puede no arrancar. Si pasa, vuelve a 128M o 160M. **Aperture Size** añade 2048MB (valor 15), que la ayuda del IFR nombra pero el menú no ofrece.
- La aplicación no recarga automáticamente si otro programa modifica la NVRAM; usa **Recargar**.
- `--apply` existe para variables estándar escribibles (`Timeout`, `PlatformLang`), pero no se usa desde la GUI.
