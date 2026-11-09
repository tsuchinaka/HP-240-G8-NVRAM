#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Genera informes Markdown a partir de los CSV de NVRAM viva."""
import csv, re
from pathlib import Path

LIVE = Path('/home/tsu/Documents/HP/analisis_nvram/live')
OUT = LIVE
SETTINGS = list(csv.DictReader(open(LIVE / 'nvram_vivo_settings_solo_existentes.csv', encoding='utf-8-sig')))
OFFSETS = list(csv.DictReader(open(LIVE / 'nvram_vivo_offsets.csv', encoding='utf-8-sig')))
VARS = list(csv.DictReader(open(LIVE / 'nvram_vivo_variables.csv', encoding='utf-8-sig')))
SUMMARY = list(csv.DictReader(open(LIVE / 'nvram_vivo_resumen.csv', encoding='utf-8-sig')))

def esc(s):
    return str(s or '').replace('|', '\\|').replace('\n', ' ').replace('\r', ' ')

# índice por (varstore, offset)
byoff = {}
for r in OFFSETS:
    byoff[(r['varstore'], r['offset'])] = r

def v(var, off):
    r = byoff.get((var, off))
    return r['valor_vivo'] if r else '—'

def row(var, off):
    r = byoff.get((var, off))
    if not r:
        return None
    return r

def table(items, headers):
    out = ['| ' + ' | '.join(headers) + ' |', '|' + '|'.join(['---'] * len(headers)) + '|']
    for it in items:
        out.append('| ' + ' | '.join(esc(x) for x in it) + ' |')
    return '\n'.join(out)

def settings_for(var, keywords=None):
    res = []
    seen = set()
    for r in SETTINGS:
        if r['varstore'] != var:
            continue
        key = (r['offset'], r['ancho_bytes'], r['nombre'])
        if key in seen:
            continue
        seen.add(key)
        if keywords:
            text = (r['nombre'] + ' ' + r['opciones']).lower()
            if not any(k.lower() in text for k in keywords):
                continue
        res.append(r)
    return res

# ---------------------------------------------------------------------------
# Informe completo, agrupado por formulario
# ---------------------------------------------------------------------------
forms = {}
for r in SETTINGS:
    key = (r['formset'], r['form'] or '(sin formulario)')
    forms.setdefault(key, []).append(r)

md = []
md.append('# NVRAM viva — inventario completo\n')
md.append('Generado desde `efivarfs` del HP 240 G8 (i3-1115G4, BIOS F.30).')
md.append(f'- Ajustes mapeados: **{len(SETTINGS)}**')
md.append(f'- Offsets únicos: **{len(OFFSETS)}**')
md.append(f'- Variables UEFI visibles: **{len(VARS)}** (incluye variables HP extra)')
md.append('')
md.append('> `Cambió` compara el byte vivo contra el store de defaults del binario `08819.bin`; no implica que sea mejor o peor.')
md.append('')
for (fs, form), rows in sorted(forms.items(), key=lambda kv: (kv[0][0], kv[0][1])):
    md.append(f'## {esc(fs)} → {esc(form)}\n')
    items = []
    for r in sorted(rows, key=lambda x: (x['varstore'], int(x['offset'], 16))):
        items.append([
            r['varstore'], r['offset'], f"w{r['ancho_bytes']}", r['nombre'] or '(sin nombre)',
            r['valor_vivo'] or '—', r['opciones'] or '—', r['cambiado_vs_default'] or ''
        ])
    md.append(table(items, ['VarStore', 'Offset', 'Ancho', 'Ajuste', 'Valor vivo', 'Opciones', 'Cambió']))
    md.append('')
(OUT / 'NVAR_VIVO_completo.md').write_text('\n'.join(md), encoding='utf-8')

# ---------------------------------------------------------------------------
# Cambios respecto a defaults
# ---------------------------------------------------------------------------
changed = [r for r in OFFSETS if r['cambiado_vs_default'] == 'SI']
md = []
md.append('# Ajustes NVRAM que difieren del default del binario\n')
md.append(f'Total: **{len(changed)}** offsets.')
md.append('')
items = []
for r in sorted(changed, key=lambda x: (x['varstore'], int(x['offset'], 16))):
    items.append([r['varstore'], r['offset'], r['nombres'], r['valor_vivo'], r['valor_default_imagen']])
md.append(table(items, ['VarStore', 'Offset', 'Ajuste', 'Valor vivo', 'Default imagen']))
(OUT / 'NVAR_VIVO_cambios.md').write_text('\n'.join(md), encoding='utf-8')

# ---------------------------------------------------------------------------
# CPU / NVMe / PCIe / memoria: todos los ajustes relacionados
# ---------------------------------------------------------------------------
cpu_keys = ['hyper-threading', 'virtualization', 'vmx', 'vt-d', 'speedstep', 'turbo', 'c-state', 'c1e',
            'package c', 'hwp', 'speed shift', 'energy efficient', 'power limit', 'flex ratio',
            'overclocking', 'voltage offset', 'offset prefix', 'boot performance', 'race to halt',
            'thermal monitor', 'edp', 'pl1', 'pl2', 'pl4', 'tvb', 'avx', 'sgx', 'software guard',
            'core ratio', 'ring ratio', 'gt ratio', 'uncore', 'dram', 'memory voltage', 'memory ratio',
            'tcl', 'trcd', 'tras', 'trfc', 'trefi', 'nmode', 'gear', 'command rate', 'c6dram',
            'p-state', 'hdc', 'package c state', 'energy performance']
nvme_keys = ['vmd', 'nvme', 'pci express root port', 'aspm', 'l1 substate', 'pcie', 'above 4g',
             'resizable', 're-size', 'bar', 'hot-plug', 'dmi link', 'root port', 'connection type',
             'sata', 'ahci', 'raid', 'rst', 'optane', 'thunderbolt', 'tcss', 'pcie speed', 'link speed',
             'detect timeout', 'completion timeout', 'common clock', 'ltr', 'obff', 'pcie storage',
             'pcie function swap', 'pcie eq', 'l1 substates', 'sata device type', 'topology']

md = []
md.append('# CPU, NVMe, PCIe y memoria — valores vivos\n')
md.append('## CPU\n')
md.append(table([
    ['Modelo', '11th Gen Intel Core i3-1115G4'],
    ['Núcleos / hilos', '2 / 4'],
    ['Frecuencia base / turbo', '3.00 GHz / 4.10 GHz'],
    ['Caché L3', '6 MiB'],
    ['Microcódigo', '0xBE'],
    ['Gobernador actual', 'powersave (EPP: performance)'],
    ['VT-x / VT-d', 'Enabled / Enabled'],
    ['Hyper-Threading', v('CpuSetup', '0x5')],
    ['Turbo Mode', v('CpuSetup', '0x16')],
    ['Speed Shift', v('CpuSetup', '0xB')],
    ['Package C-State Limit', v('CpuSetup', '0x4B')],
    ['Power Limit 1 (PL1)', v('CpuSetup', '0x17') + ' mW'],
    ['Power Limit 2 (PL2)', v('CpuSetup', '0x1E') + ' mW'],
    ['Power Limit 4 (PL4)', v('CpuSetup', '0x2B') + ' mW'],
    ['Platform PL1', v('CpuSetup', '0x32') + ' mW'],
    ['Platform PL2', v('CpuSetup', '0x38') + ' mW'],
    ['OverClocking Feature', v('CpuSetup', '0x135')],
    ['Core Voltage Offset', v('CpuSetup', '0x13B') + ' (' + v('CpuSetup', '0x13D') + ')'],
    ['Ring Voltage Offset', v('CpuSetup', '0x147') + ' (' + v('CpuSetup', '0x149') + ')'],
    ['Uncore Voltage Offset', v('SaSetup', '0x1E6') + ' (' + v('SaSetup', '0x1E8') + ')'],
    ['GT Voltage Offset', v('SaSetup', '0x1EE') + ' (' + v('SaSetup', '0x1F0') + ')'],
    ['Turbo Ratio 1–8 cores', v('CpuSetup', '0xD6') + ' … ' + v('CpuSetup', '0xDD')],
], ['Dato', 'Valor']))
md.append('')
md.append('### Todos los ajustes de CPU / power')
items = []
for r in sorted(settings_for('CpuSetup', cpu_keys), key=lambda x: int(x['offset'], 16)):
    items.append([r['offset'], r['nombre'], r['valor_vivo'], r['opciones'], r['cambiado_vs_default']])
md.append(table(items, ['Offset', 'Ajuste', 'Valor vivo', 'Opciones', 'Cambió']))
md.append('')
md.append('## NVMe / PCIe / almacenamiento\n')
md.append(table([
    ['NVMe', 'ADATA LEGEND 710 238.5 GiB'],
    ['Firmware', 'VC0S036P'],
    ['Serie', '2N322LQDHG2L'],
    ['Enlace PCIe', '8.0 GT/s x4 (PCIe 3.0 x4)'],
    ['Controlador', 'NVMe nativo, PCI 01:00.0'],
    ['VMD Controller', v('SaSetup', '0x101')],
    ['VMD Global Mapping', v('SaSetup', '0x428')],
    ['Root Port 5 (NVMe)', v('PchSetup', '0xFD')],
    ['Root Port 9 (WiFi) / 10 (Ethernet)', v('PchSetup', '0x101') + ' / ' + v('PchSetup', '0x102')],
    ['ASPM RP5 / RP9 / RP10', v('PchSetup', '0x115') + ' / ' + v('PchSetup', '0x119') + ' / ' + v('PchSetup', '0x11A')],
    ['L1 Substates RP5 / RP10', v('PchSetup', '0x27D') + ' / ' + v('PchSetup', '0x282')],
    ['SATA Mode', v('PchSetup', '0x49')],
    ['SATA Controller', v('PchSetup', '0x48')],
    ['Intel RST/Optane', 'RstOptaneConfig=0, HpOptaneStatus=0, IntelVmdOsVariable=0'],
    ['Above 4G Decoding', v('PCI_COMMON', '0x3')],
    ['Re-Size BAR', v('PCI_COMMON', '0x4')],
    ['PCIE Resizable BAR (SA)', v('SaSetup', '0x431')],
    ['Temperatura NVMe', '34.9 °C'],
], ['Dato', 'Valor']))
md.append('')
md.append('### Todos los ajustes NVMe/PCIe/almacenamiento')
items = []
for var in ['PchSetup', 'SaSetup', 'PCI_COMMON']:
    for r in sorted(settings_for(var, nvme_keys), key=lambda x: int(x['offset'], 16)):
        items.append([r['varstore'], r['offset'], r['nombre'], r['valor_vivo'], r['opciones'], r['cambiado_vs_default']])
md.append(table(items, ['VarStore', 'Offset', 'Ajuste', 'Valor vivo', 'Opciones', 'Cambió']))
md.append('')
md.append('## Memoria\n')
md.append(table([
    ['Total', '15.9 GiB (16 GB): 2×8 GB DDR4-2667'],
    ['Slots', '2 (ocupados), máximo 32 GB'],
    ['Memoria usada / disponible', '4.5 GiB / 10 GiB'],
    ['Voltaje', v('SaSetup', '0x3')],
    ['Memory Ratio', v('SaSetup', '0xE')],
    ['tCL', v('SaSetup', '0x10')],
    ['tCWL', v('SaSetup', '0x11')],
    ['tFAW', v('SaSetup', '0x12')],
    ['tRAS', v('SaSetup', '0x14')],
    ['tRCD/tRP', v('SaSetup', '0x16')],
    ['tREFI', v('SaSetup', '0x17')],
    ['tRFC', v('SaSetup', '0x19')],
    ['tRTP', v('SaSetup', '0x1C')],
    ['tWR', v('SaSetup', '0x1D')],
    ['NMode', v('SaSetup', '0x1F')],
], ['Dato', 'Valor']))
md.append('')
md.append('## Gráficos\n')
md.append(table([
    ['iGPU', 'Intel UHD Graphics G4 (Tiger Lake GT2)'],
    ['Driver', 'i915'],
    ['Internal Graphics', v('SaSetup', '0xC0')],
    ['DVMT Pre-Allocated', v('SaSetup', '0x84')],
    ['DVMT Total Gfx Mem', v('SaSetup', '0x85')],
    ['Primary Display', v('SaSetup', '0xBA')],
], ['Dato', 'Valor']))
(OUT / 'NVAR_VIVO_CPU_NVME.md').write_text('\n'.join(md), encoding='utf-8')

# ---------------------------------------------------------------------------
# Resumen general
# ---------------------------------------------------------------------------
md = []
md.append('# NVRAM viva del HP 240 G8 — resumen\n')
md.append('## Equipo\n')
md.append(table([
    ['Modelo', 'HP 240 G8 Notebook PC'],
    ['Placa', 'HP 8819 (rev 43.12)'],
    ['BIOS', 'AMI F.30, fecha 05/12/2026'],
    ['CPU', 'Intel Core i3-1115G4 (2C/4T, 4.1 GHz, 6 MB L3, microcódigo 0xBE)'],
    ['RAM', '16 GB: 2×8 GB DDR4-2667 (2 slots, máx. 32 GB)'],
    ['GPU', 'Intel UHD Graphics G4 (i915)'],
    ['NVMe', 'ADATA LEGEND 710 238.5 GiB, FW VC0S036P, PCIe 3.0 x4'],
    ['WiFi/BT', 'Realtek RTL8822CE (WiFi 5 + Bluetooth)'],
    ['Ethernet', 'Realtek RTL8111/8168/8211/8411'],
    ['Audio', 'Realtek ALC236 + Intel HDA/HDMI'],
    ['Cámara', 'HP TrueVision HD (0408:5365)'],
    ['TPM', 'TPM 2.0, interfaz CRB, habilitado'],
    ['Secure Boot', 'Deshabilitado (Setup Mode)'],
    ['SO', 'CachyOS, kernel 7.3.1, raíz btrfs en nvme0n1p2'],
], ['Dato', 'Valor']))
md.append('')
md.append('## Estado NVRAM\n')
md.append(f'- Variables UEFI visibles: **{len(VARS)}**')
md.append(f'- Ajustes HII mapeados: **{len(SETTINGS)}** en **{len(OFFSETS)}** offsets únicos.')
md.append(f'- Ajustes que difieren del default del binario: **{len(changed)}**.')
from collections import Counter
form_counts = Counter(r['form'] for r in SETTINGS)
md.append(f'- Formularios/submenús cubiertos: **{len(form_counts)}**. Mayores: ' + ', '.join(f'`{k}` ({v})' for k, v in form_counts.most_common(8)) + '.')
md.append('- Variables HP espejo: `HPALCSetup`=`ALCSetup`, `HPAmiTse`=`AMITSESetup`, `HPPlatformLang`=`PlatformLang`, `HPTimeout`=`Timeout`.')
md.append('- Variables HP privadas sin IFR público: `HPSetupData` (118 B), `NewHPSetupData` (1024 B), `SetupDefault` (2722 B), `TimeOutDefault`. Sus bytes están en `nvram_vivo_variables.csv` y `live_raw/`.')
md.append('')
md.append('## CPU / energía\n')
md.append(table([
    ['Microcódigo', '0xBE'],
    ['Frecuencia actual / gobernador', '4.0 GHz / powersave (EPP: performance), boost activo'],
    ['Hyper-Threading', v('CpuSetup', '0x5')],
    ['Intel VMX', v('CpuSetup', '0xB9')],
    ['VT-d', v('SaSetup', '0x87')],
    ['Turbo Mode', v('CpuSetup', '0x16')],
    ['Speed Shift', v('CpuSetup', '0xB')],
    ['Package C-State Limit', v('CpuSetup', '0x4B')],
    ['PL1 / PL2 / PL4', v('CpuSetup', '0x17') + ' / ' + v('CpuSetup', '0x1E') + ' / ' + v('CpuSetup', '0x2B') + ' mW'],
    ['Platform PL1 / PL2', v('CpuSetup', '0x32') + ' / ' + v('CpuSetup', '0x38') + ' mW'],
    ['OverClocking Feature', v('CpuSetup', '0x135')],
    ['Undervolt Core / Ring / Uncore / GT', '-50 / -50 / -50 / -50 mV'],
    ['Turbo Ratio 1–8 cores', '41 (4.1 GHz)'],
], ['Ajuste', 'Valor vivo']))
md.append('')
md.append('## NVMe / PCIe\n')
md.append(table([
    ['VMD Controller', v('SaSetup', '0x101')],
    ['NVMe nativo', 'Sí: PCI 01:00.0, sin controlador VMD'],
    ['Enlace', '8.0 GT/s x4 (PCIe 3.0 x4)'],
    ['ASPM RP5 / RP9 / RP10', v('PchSetup', '0x115') + ' / ' + v('PchSetup', '0x119') + ' / ' + v('PchSetup', '0x11A')],
    ['L1 Substates RP5 / RP10', v('PchSetup', '0x27D') + ' / ' + v('PchSetup', '0x282')],
    ['SATA Mode', v('PchSetup', '0x49')],
    ['Above 4G Decoding', v('PCI_COMMON', '0x3')],
    ['Re-Size BAR', v('PCI_COMMON', '0x4')],
], ['Ajuste', 'Valor vivo']))
md.append('')
md.append('## Seguridad\n')
md.append(table([
    ['Secure Boot', v('SecureBootSetup', '0x0')],
    ['Secure Boot Mode', v('SecureBootSetup', '0x1')],
    ['Setup Mode', 'Sí (SetupMode=1)'],
    ['PK / KEK / db activos', 'No (solo dbx y variables Default)'],
    ['TPM Device', v('Setup', '0xA3A')],
    ['TPM State', v('Setup', '0xA3B')],
    ['TPM 2.0', v('Setup', '0xE') + ', ' + v('Setup', '0x12')],
    ['BIOS Lock', v('PchSetup', '0x1C')],
    ['IOMMU pre-boot', v('Setup', '0x8CB')],
    ['DMA Control Guarantee', v('SaSetup', '0x92')],
    ['BME DMA Mitigation', v('PCI_COMMON', '0x6')],
    ['ITBT DMA0 / DMA1', v('SaSetup', '0xC9') + ' / ' + v('SaSetup', '0xCA')],
    ['Thunderbolt', v('Setup', '0x6D3')],
], ['Ajuste', 'Valor vivo']))
md.append('')
md.append('## Red / Bluetooth / USB\n')
md.append(table([
    ['Ethernet LAN', v('ALCSetup', '0x1')],
    ['Wireless LAN', v('ALCSetup', '0x2')],
    ['Bluetooth', v('ALCSetup', '0x3')],
    ['Network Stack', v('NetworkStackVar', '0x0')],
    ['IPv4 / IPv6 PXE', v('NetworkStackVar', '0x1') + ' / ' + v('NetworkStackVar', '0x2')],
    ['Wake on LAN', v('PchSetup', '0xC')],
    ['Wake on WLAN/BT', v('PchSetup', '0xE')],
    ['S4/S5 LAN Wake', v('Setup', '0xAA1')],
    ['USB Support', v('UsbSupport', '0x0')],
    ['Legacy USB Support', v('UsbSupport', '0x1')],
    ['XHCI Legacy', v('UsbSupport', '0x2A')],
    ['Restrict USB Devices', v('ALCSetup', '0x17')],
], ['Ajuste', 'Valor vivo']))
md.append('')
md.append('## Batería / térmica\n')
md.append(table([
    ['Batería', '30.663 Wh diseño/completa, 29.892 Wh (97%), 1098 ciclos'],
    ['Estado', 'Cargando, 3.55 W, 13.04 V'],
    ['CPU Package', '82 °C'],
    ['NVMe', '34.9 °C'],
    ['ACPI', '69 °C'],
    ['Fan Always On', v('Setup', '0xA3D')],
    ['Intel Dynamic Tuning', v('Setup', '0x5FE')],
    ['Battery Remaining Time', v('Setup', '0xA97')],
], ['Dato', 'Valor']))
md.append('')
md.append('## Cambios respecto al default del binario\n')
md.append(f'Los **{len(changed)}** ajustes modificados están en `NVAR_VIVO_cambios.md`. Los más relevantes:')
md.append('- VMD: `Enabled` → **`Disabled`** (por eso el NVMe es nativo).')
md.append('- OverClocking Feature: `Disabled` → **`Enabled`**; offsets de voltaje Core/Ring/Uncore/GT a **-50 mV**.')
md.append('- PL1/PL2/PL4 y Platform PL1/PL2: valores personalizados (28/35/48 W).')
md.append('- Turbo Ratio Limits: 41 en todos los núcleos.')
md.append('- TPM State: `Disabled` → **`Enabled`**.')
md.append('- Network Stack + PXE IPv4/IPv6: `Disabled` → **`Enabled`**.')
md.append('- Fast Boot: `Enabled` → **`Disabled`**.')
md.append('- ASPM de root ports NVMe (RP5) y Ethernet (RP10): `Auto` → **`L1`**.')
md.append('')
md.append('## Archivos\n')
md.append('- `NVAR_VIVO_completo.md` — todos los ajustes agrupados por formulario/submenú.')
md.append('- `NVAR_VIVO_CPU_NVME.md` — CPU, NVMe, PCIe, memoria y gráficos, con todas las opciones.')
md.append('- `NVAR_VIVO_cambios.md` — los 92 ajustes distintos del default.')
md.append('- `nvram_vivo_settings.csv` — todas las preguntas HII con valor vivo y default.')
md.append('- `nvram_vivo_offsets.csv` — tabla deduplicada por variable+offset.')
md.append('- `nvram_vivo_variables.csv` — las 202 variables UEFI con datos hex.')
md.append('- `live_raw/*.bin` — cuerpo binario limpio de cada variable.')
(OUT / 'NVAR_VIVO_resumen.md').write_text('\n'.join(md), encoding='utf-8')

# ---------------------------------------------------------------------------
# Lista de todas las variables UEFI visibles
# ---------------------------------------------------------------------------
md = []
md.append('# Variables UEFI visibles en efivarfs\n')
md.append(f'Total: **{len(VARS)}** variables. Los datos completos en hexadecimal están en `nvram_vivo_variables.csv`.')
md.append('')
items = []
for r in sorted(VARS, key=lambda x: (x['variable'].lower(), x['guid'])):
    items.append([r['variable'], r['guid'], r['atributos'], r['tamano'], r['igual_a_default_imagen']])
md.append(table(items, ['Variable', 'GUID', 'Atributos', 'Bytes', '¿Igual al default del binario?']))
(OUT / 'NVAR_VIVO_variables.md').write_text('\n'.join(md), encoding='utf-8')

print('Generado:')
for f in ['NVAR_VIVO_completo.md', 'NVAR_VIVO_CPU_NVME.md', 'NVAR_VIVO_cambios.md', 'NVAR_VIVO_resumen.md', 'NVAR_VIVO_variables.md']:
    p = OUT / f
    print(f'  {p} ({p.stat().st_size} bytes)')
