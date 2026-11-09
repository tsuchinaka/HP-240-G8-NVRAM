# NVRAM viva del HP 240 G8 — resumen

## Equipo

| Dato | Valor |
|---|---|
| Modelo | HP 240 G8 Notebook PC |
| Placa | HP 8819 (rev 43.12) |
| BIOS | AMI F.30, fecha 05/12/2026 |
| CPU | Intel Core i3-1115G4 (2C/4T, 4.1 GHz, 6 MB L3, microcódigo 0xBE) |
| RAM | 16 GB: 2×8 GB DDR4-2667 (2 slots, máx. 32 GB) |
| GPU | Intel UHD Graphics G4 (i915) |
| NVMe | ADATA LEGEND 710 238.5 GiB, FW VC0S036P, PCIe 3.0 x4 |
| WiFi/BT | Realtek RTL8822CE (WiFi 5 + Bluetooth) |
| Ethernet | Realtek RTL8111/8168/8211/8411 |
| Audio | Realtek ALC236 + Intel HDA/HDMI |
| Cámara | HP TrueVision HD (0408:5365) |
| TPM | TPM 2.0, interfaz CRB, habilitado |
| Secure Boot | Deshabilitado (Setup Mode) |
| SO | CachyOS, kernel 7.3.1, raíz btrfs en nvme0n1p2 |

## Estado NVRAM

- Variables UEFI visibles: **202**
- Ajustes HII mapeados: **3931** en **3909** offsets únicos.
- Ajustes que difieren del default del binario: **92**.
- Formularios/submenús cubiertos: **165**. Mayores: `Control Logic options` (210), `Connectivity Configuration` (173), `SATA And RST Configuration` (118), `Debug` (114), `Extra options ` (96), `Memory Configuration` (87), `PCI Express Root Port 1` (85), `PCI Express Root Port 2` (85).
- Variables HP espejo: `HPALCSetup`=`ALCSetup`, `HPAmiTse`=`AMITSESetup`, `HPPlatformLang`=`PlatformLang`, `HPTimeout`=`Timeout`.
- Variables HP privadas sin IFR público: `HPSetupData` (118 B), `NewHPSetupData` (1024 B), `SetupDefault` (2722 B), `TimeOutDefault`. Sus bytes están en `nvram_vivo_variables.csv` y `live_raw/`.

## CPU / energía

| Ajuste | Valor vivo |
|---|---|
| Microcódigo | 0xBE |
| Frecuencia actual / gobernador | 4.0 GHz / powersave (EPP: performance), boost activo |
| Hyper-Threading | Enabled (1) |
| Intel VMX | Enabled (1) |
| VT-d | Enabled (1) |
| Turbo Mode | Enabled (1) |
| Speed Shift | Enabled (1) |
| Package C-State Limit | Auto (255) |
| PL1 / PL2 / PL4 | 28000 (0x6D60) / 35000 (0x88B8) / 48000 (0xBB80) mW |
| Platform PL1 / PL2 | 28000 (0x6D60) / 35000 (0x88B8) mW |
| OverClocking Feature | Enabled (1) |
| Undervolt Core / Ring / Uncore / GT | -50 / -50 / -50 / -50 mV |
| Turbo Ratio 1–8 cores | 41 (4.1 GHz) |

## NVMe / PCIe

| Ajuste | Valor vivo |
|---|---|
| VMD Controller | Disabled (0) |
| NVMe nativo | Sí: PCI 01:00.0, sin controlador VMD |
| Enlace | 8.0 GT/s x4 (PCIe 3.0 x4) |
| ASPM RP5 / RP9 / RP10 | L1 (2) / Disabled (0) / L1 (2) |
| L1 Substates RP5 / RP10 | L1.1 & L1.2 (2) / L1.1 & L1.2 (2) |
| SATA Mode | AHCI (0) |
| Above 4G Decoding | Enabled (1) |
| Re-Size BAR | Disabled (0) |

## Seguridad

| Ajuste | Valor vivo |
|---|---|
| Secure Boot | Disabled (0) |
| Secure Boot Mode | Custom (1) |
| Setup Mode | Sí (SetupMode=1) |
| PK / KEK / db activos | No (solo dbx y variables Default) |
| TPM Device | Available (1) |
| TPM State | Enabled (2) |
| TPM 2.0 | TCG_2 (2), CRB (0) |
| BIOS Lock | Enabled (1) |
| IOMMU pre-boot | Enable IOMMU during boot (1) |
| DMA Control Guarantee | Enabled (1) |
| BME DMA Mitigation | Disabled (0) |
| ITBT DMA0 / DMA1 | Disabled (0) / Disabled (0) |
| Thunderbolt | Disabled (0) |

## Red / Bluetooth / USB

| Ajuste | Valor vivo |
|---|---|
| Ethernet LAN | Enabled (1) |
| Wireless LAN | Enabled (1) |
| Bluetooth | Enabled (1) |
| Network Stack | Enabled (1) |
| IPv4 / IPv6 PXE | Enabled (1) / Enabled (1) |
| Wake on LAN | Enabled (1) |
| Wake on WLAN/BT | Disabled (0) |
| S4/S5 LAN Wake | Enabled (1) |
| USB Support | Enabled (1) |
| Legacy USB Support | Enabled (0) |
| XHCI Legacy | Enabled (1) |
| Restrict USB Devices | Allow all USB devices (0) |

## Batería / térmica

| Dato | Valor |
|---|---|
| Batería | 30.663 Wh diseño/completa, 29.892 Wh (97%), 1098 ciclos |
| Estado | Cargando, 3.55 W, 13.04 V |
| CPU Package | 82 °C |
| NVMe | 34.9 °C |
| ACPI | 69 °C |
| Fan Always On | Disabled (0) |
| Intel Dynamic Tuning | Enabled (1) |
| Battery Remaining Time | Enabled (1) |

## Cambios respecto al default del binario

Los **92** ajustes modificados están en `NVAR_VIVO_cambios.md`. Los más relevantes:
- VMD: `Enabled` → **`Disabled`** (por eso el NVMe es nativo).
- OverClocking Feature: `Disabled` → **`Enabled`**; offsets de voltaje Core/Ring/Uncore/GT a **-50 mV**.
- PL1/PL2/PL4 y Platform PL1/PL2: valores personalizados (28/35/48 W).
- Turbo Ratio Limits: 41 en todos los núcleos.
- TPM State: `Disabled` → **`Enabled`**.
- Network Stack + PXE IPv4/IPv6: `Disabled` → **`Enabled`**.
- Fast Boot: `Enabled` → **`Disabled`**.
- ASPM de root ports NVMe (RP5) y Ethernet (RP10): `Auto` → **`L1`**.

## Archivos

- `NVAR_VIVO_completo.md` — todos los ajustes agrupados por formulario/submenú.
- `NVAR_VIVO_CPU_NVME.md` — CPU, NVMe, PCIe, memoria y gráficos, con todas las opciones.
- `NVAR_VIVO_cambios.md` — los 92 ajustes distintos del default.
- `nvram_vivo_settings.csv` — todas las preguntas HII con valor vivo y default.
- `nvram_vivo_offsets.csv` — tabla deduplicada por variable+offset.
- `nvram_vivo_variables.csv` — las 202 variables UEFI con datos hex.
- `live_raw/*.bin` — cuerpo binario limpio de cada variable.