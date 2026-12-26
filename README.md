# HP 240 G8 · NVRAM

Análisis del BIOS **AMI F.30** (BID `08819`) del **HP 240 G8** / 246 G8 (placa 8819, Tiger Lake) y un editor de los ajustes NVRAM de ese firmware.

## Contenido

- [`hp-nvram-editor/`](hp-nvram-editor/) — editor en Rust + GPUI. Funciona en Linux y en macOS (hackintosh con OpenCore). Lee las variables vivas y puede aplicar cambios con un helper UEFI o guardarlos en una imagen modificada. Ver su [README](hp-nvram-editor/README.md).
- [`analisis_nvram/`](analisis_nvram/) — scripts y catálogo IFR: variables, offsets, formularios y comparación con la NVRAM viva.

## Qué no está en el repositorio

- La imagen `08819.bin`, su firma y el volcado UEFITool. Es firmware de HP/AMI; hace falta una copia local (o `HP_NVRAM_IMAGE`) para compilar y usar el editor.
- Los dumps crudos de la NVRAM de la máquina de desarrollo (`live_raw/`, cuerpos binarios y el hex completo de las variables vivas).
- `target/` y el resto de artefactos de compilación.

## Aviso

Modificar la BIOS o la NVRAM puede dejar el equipo sin arrancar. Conserva la imagen original y un método de recuperación (programador SPI o equivalente) antes de escribir nada.
