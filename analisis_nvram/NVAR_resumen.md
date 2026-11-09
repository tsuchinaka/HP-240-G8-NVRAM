# Análisis de variables NVRAM — HP BIOS `08819.bin`

## 1. Identificación de la imagen

- Imagen: `08819.bin`, 16 MiB, formato **Intel Serial Flash / PCH ROM** (descriptor + región ME + región BIOS).
- ID de BIOS: `$BID08819`, versión **F.30**.
- Plataforma: **HP OPP 14 TGL DSx / Non-DSx** (Intel Tiger Lake, 11ª generación).
- Firmware: **AMI Aptio V**; volúmenes FFSv2 extraídos con UEFITool NE A76; IFR extraído con IFRExtractor-RS 1.6.1.
- El archivo `08819.sig` es la firma RSA de la imagen; no contiene variables NVRAM.

## 2. Almacén NVRAM localizado

- Volumen FV: `0x803000` (el FV principal de NVRAM), archivo `CEF5B9A3-476D-497F-9FDC-E98143E0422C` tipo RAW.
- Entrada contenedora: **`StdDefaults`**, GUID `4599D26F-1A11-49B8-B91F-858745CFF824`, atributos `83h`.
- Dentro de `StdDefaults` está el store real con las variables y una GUID store de 16 entradas (`0x804E19`).
- El store externo tiene otra GUID store de 1 entrada (`0x832FF0`) que resuelve el GUID del contenedor.

## 3. Variables NVRAM presentes en el binario (21 + contenedor)

| # | Variable | GUID | Atributos | Offset | Datos |
|---:|---|---|---|---:|---:|
| 1 | `Setup` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | `0x83` | `0x8030A7` | 0xAA2 (2722) |
| 2 | `PlatformLang` | `8BE4DF61-93CA-11D2-AA0D-00E098032B8C` | `0x83` | `0x803B5A` | 0x6 (6) |
| 3 | `Timeout` | `8BE4DF61-93CA-11D2-AA0D-00E098032B8C` | `0x83` | `0x803B78` | 0x2 (2) |
| 4 | `AMITSESetup` | `C811FA38-42C8-4579-A9BB-60E94EDDFB34` | `0x83` | `0x803B8D` | 0x41 (65) |
| 5 | `CpuSetup` | `B08F97FF-E6E8-4193-A997-5E9E9B0ADB32` | `0x83` | `0x803BE5` | 0x249 (585) |
| 6 | `SaSetup` | `72C5E28C-7783-43A1-8767-FAD73FCCAFA4` | `0x83` | `0x803E42` | 0x440 (1088) |
| 7 | `PchSetup` | `4570B7F1-ADE8-4943-8DC3-406472842384` | `0x83` | `0x804295` | 0x6C8 (1736) |
| 8 | `MeSetup` | `5432122D-D034-49D2-A6DE-65A829EB4C74` | `0x83` | `0x804971` | 0x35 (53) |
| 9 | `MeSetupStorage` | `5432122D-D034-49D2-A6DE-65A829EB4C74` | `0x83` | `0x8049B9` | 0x11 (17) |
| 10 | `IccAdvancedSetupDataVar` | `64192DCA-D034-49D2-A6DE-65A829EB4C74` | `0x83` | `0x8049E4` | 0x8 (8) |
| 11 | `SiSetup` | `AAF8E719-48F8-4099-A6F7-645FBD694C3D` | `0x83` | `0x804A0F` | 0x7 (7) |
| 12 | `DebugConfigData` | `DE0A5E74-4E3E-3D96-A440-2C96ECBD3C97` | `0x83` | `0x804A29` | 0x11 (17) |
| 13 | `AmiWrapperSetup` | `C61C31A3-CB5D-46DD-9FE5-8A82BBC72483` | `0x83` | `0x804A55` | 0x5 (5) |
| 14 | `SioSetupData` | `6B0CC1BC-910F-411E-B6CB-0E314D0BB8C1` | `0x83` | `0x804A75` | 0x1 (1) |
| 15 | `UsbSupport` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | `0x83` | `0x804A8E` | 0x31 (49) |
| 16 | `NetworkStackVar` | `D1405D16-7AFC-4695-BB12-41459D3695A2` | `0x83` | `0x804AD5` | 0x8 (8) |
| 17 | `SdioDevConfiguration` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | `0x83` | `0x804AF8` | 0x52 (82) |
| 18 | `SecureBootSetup` | `7B59104A-C00D-4158-87FF-F04D6396A915` | `0x83` | `0x804B6A` | 0x7 (7) |
| 19 | `ALCSetup` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | `0x83` | `0x804B8C` | 0x100 (256) |
| 20 | `ROM_CMN` | `97CDC6BE-7792-4782-BA6D-E6E3BB56ACD8` | `0x83` | `0x804CA0` | 0x138 (312) |
| 21 | `PCI_COMMON` | `ACA9F304-21E2-4852-9875-7FF4881D67A5` | `0x83` | `0x804DEB` | 0x8 (8) |

## 4. Ajustes HII/IFR que usan esas variables

- Formset principal: `7B59104A-C00D-4158-87FF-F04D6396A915` — **Setup**.
- VarStores declarados en el formset principal: **86**.
- Formularios: **260**; preguntas con VarStore/offset: **4376**.
- Preguntas que apuntan a variables realmente presentes en el store NVAR: **4003** (offsets únicos: **3981**).

| Variable | GUID | Tamaño | Preguntas | Offsets únicos |
|---|---|---:|---:|---:|
| `Setup` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | 0xAA2 (2722) | 1342 | 1326 |
| `PlatformLang` | `8BE4DF61-93CA-11D2-AA0D-00E098032B8C` | 0x6 (6) | 2 | 1 |
| `Timeout` | `8BE4DF61-93CA-11D2-AA0D-00E098032B8C` | 0x2 (2) | 2 | 1 |
| `AMITSESetup` | `C811FA38-42C8-4579-A9BB-60E94EDDFB34` | 0x41 (65) | 5 | 3 |
| `CpuSetup` | `B08F97FF-E6E8-4193-A997-5E9E9B0ADB32` | 0x249 (585) | 328 | 328 |
| `SaSetup` | `72C5E28C-7783-43A1-8767-FAD73FCCAFA4` | 0x440 (1088) | 847 | 847 |
| `PchSetup` | `4570B7F1-ADE8-4943-8DC3-406472842384` | 0x6C8 (1736) | 1288 | 1286 |
| `MeSetup` | `5432122D-D034-49D2-A6DE-65A829EB4C74` | 0x35 (53) | 47 | 47 |
| `MeSetupStorage` | `5432122D-D034-49D2-A6DE-65A829EB4C74` | 0x11 (17) | 15 | 15 |
| `IccAdvancedSetupDataVar` | `64192DCA-D034-49D2-A6DE-65A829EB4C74` | 0x8 (8) | 7 | 7 |
| `SiSetup` | `AAF8E719-48F8-4099-A6F7-645FBD694C3D` | 0x7 (7) | 5 | 5 |
| `DebugConfigData` | `DE0A5E74-4E3E-3D96-A440-2C96ECBD3C97` | 0x11 (17) | 13 | 13 |
| `AmiWrapperSetup` | `C61C31A3-CB5D-46DD-9FE5-8A82BBC72483` | 0x5 (5) | 4 | 4 |
| `SioSetupData` | `6B0CC1BC-910F-411E-B6CB-0E314D0BB8C1` | 0x1 (1) | 1 | 1 |
| `UsbSupport` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | 0x31 (49) | 43 | 43 |
| `NetworkStackVar` | `D1405D16-7AFC-4695-BB12-41459D3695A2` | 0x8 (8) | 7 | 7 |
| `SdioDevConfiguration` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | 0x52 (82) | 18 | 18 |
| `SecureBootSetup` | `7B59104A-C00D-4158-87FF-F04D6396A915` | 0x7 (7) | 3 | 3 |
| `ALCSetup` | `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` | 0x100 (256) | 18 | 18 |
| `ROM_CMN` | `97CDC6BE-7792-4782-BA6D-E6E3BB56ACD8` | 0x138 (312) | 2 | 2 |
| `PCI_COMMON` | `ACA9F304-21E2-4852-9875-7FF4881D67A5` | 0x8 (8) | 6 | 6 |

## 5. Archivos generados

| Archivo | Contenido |
|---|---|
| `nvram_variables.csv` | Las 21 variables del store + contenedor: GUID, atributos, offset, tamaños, SHA-256 y datos en hexadecimal. |
| `nvram_variables.json` | Lo mismo en JSON, con las GUID stores resueltas. |
| `nvram_varstores.csv` | Los 86+ VarStores declarados por los formset HII, indicando si están o no en el store del binario. |
| `nvram_settings.csv` | Todas las preguntas HII de todos los formsets con su VarStore, offset, opciones, default y valor decodificado. |
| `nvram_settings_solo_store.csv` | Solo las preguntas de variables presentes en el store NVAR. |
| `nvram_offsets_solo_store.csv` | Tabla deduplicada por variable+offset (la más cómoda para modificar valores). |
| `nvram_raw/<Variable>.bin` | Datos binarios crudos de cada variable. |

## 6. Notas importantes

- Este binario contiene el **store de valores por defecto** (`StdDefaults`). Es lo que la BIOS carga al hacer un reset de NVRAM. Los valores “en vivo” del portátil pueden diferir si el equipo ya guardó ajustes.
- Para leer los valores reales del equipo hay que volcar su flash SPI (por ejemplo con `flashrom`, `fpt -d` o CHIPSEC) y repetir este análisis sobre ese volcado.
- Modificar offsets a ciegas puede dejar el equipo sin arranque o romper Secure Boot. Los offsets de `nvram_offsets_solo_store.csv` están calculados sobre el cuerpo de cada variable, no sobre la imagen completa.
- El GUID `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` agrupa la mayoría de variables de setup de AMI (`Setup`, `UsbSupport`, `ALCSetup`, `SdioDevConfiguration`, etc.).
