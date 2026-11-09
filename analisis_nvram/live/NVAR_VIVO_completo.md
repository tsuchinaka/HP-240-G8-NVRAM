# NVRAM viva — inventario completo

Generado desde `efivarfs` del HP 240 G8 (i3-1115G4, BIOS F.30).
- Ajustes mapeados: **3931**
- Offsets únicos: **3909**
- Variables UEFI visibles: **202** (incluye variables HP extra)

> `Cambió` compara el byte vivo contra el store de defaults del binario `08819.bin`; no implica que sea mejor o peor.

## Option ROM Dispatch Policy → Option ROM Dispatch Policy

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| ROM_CMN | 0xA | w1 | Primary Video Ignore | Enabled (1) | Disabled=0; Enabled=1 | NO |
| ROM_CMN | 0xB | w1 | Restore if Failure | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA33 | w1 | (sin nombre) | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA34 | w1 | (sin nombre) | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA35 | w1 | (sin nombre) | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA36 | w1 | (sin nombre) | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA37 | w1 | (sin nombre) | Enabled (1) | Disabled=0; Enabled=1 | NO |

## PCI Subsystem Settings → PCI Subsystem Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PCI_COMMON | 0x1 | w1 | Restore PCIE Registers | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x2 | w1 | Hot-Plug Support | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x3 | w1 | Above 4G Decoding | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x4 | w1 | Re-Size BAR Support | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x6 | w1 | BME DMA Mitigation | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x7 | w1 | Don't Reset VC-TC Mapping | Enabled (1) | Disabled=0; Enabled=1 | NO |

## Setup →   View/Configure Turbo Options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x17 | w4 | Power Limit 1 | 28000 (0x6D60) | Min=0; Max=4095875; Step=125 | SI |
| CpuSetup | 0x1B | w1 | Power Limit 1 Override | Enabled (1) | Disabled=0; Enabled=1 | SI |
| CpuSetup | 0x1C | w1 | Power Limit 1 Time Window | 28 (28) | 0=0; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6; 7=7; 8=8; 10=10; 12=12; 14=14; 16=16; 20=20; 24=24; 28=28; 32=32; 40=40; 48=48; 56=56; 64=64; 80=80; 96=96; 112=112; 128=128 | SI |
| CpuSetup | 0x1D | w1 | Power Limit 2 Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x1E | w4 | Power Limit 2 | 35000 (0x88B8) | Min=0; Max=4095875; Step=125 | SI |
| CpuSetup | 0x30 | w1 | Package Power Limit MSR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x3C | w1 | Energy Efficient P-state | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xD6 | w1 | 1-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xD7 | w1 | 2-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xD8 | w1 | 3-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xD9 | w1 | 4-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xDA | w1 | 5-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xDB | w1 | 6-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xDC | w1 | 7-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0xDD | w1 | 8-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| CpuSetup | 0x130 | w1 | Energy Efficient Turbo | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup →  Gen3 Endpoint Hint value for each Lane

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0xAC | w1 | Lane 0 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xAD | w1 | Lane 1 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xAE | w1 | Lane 2 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xAF | w1 | Lane 3 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xB0 | w1 | Lane 4 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xB1 | w1 | Lane 5 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xB2 | w1 | Lane 6 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0xB3 | w1 | Lane 7 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x270 | w1 | Lane 0 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x271 | w1 | Lane 1 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x272 | w1 | Lane 2 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x273 | w1 | Lane 3 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x274 | w1 | Lane 4 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x275 | w1 | Lane 5 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x276 | w1 | Lane 6 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x277 | w1 | Lane 7 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x278 | w1 | Lane 8 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x279 | w1 | Lane 9 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x27A | w1 | Lane 10 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x27B | w1 | Lane 11 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x27C | w1 | Lane 12 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x27D | w1 | Lane 13 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x27E | w1 | Lane 14 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x27F | w1 | Lane 15 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x280 | w1 | Lane 16 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x281 | w1 | Lane 17 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x282 | w1 | Lane 18 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x283 | w1 | Lane 19 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |

## Setup →  Gen3 Endpoint Preset value for each Lane

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0xA4 | w1 | Lane 0 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA5 | w1 | Lane 1 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA6 | w1 | Lane 2 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA7 | w1 | Lane 3 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA8 | w1 | Lane 4 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA9 | w1 | Lane 5 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xAA | w1 | Lane 6 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xAB | w1 | Lane 7 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x25C | w1 | Lane 0 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x25D | w1 | Lane 1 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x25E | w1 | Lane 2 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x25F | w1 | Lane 3 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x260 | w1 | Lane 4 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x261 | w1 | Lane 5 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x262 | w1 | Lane 6 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x263 | w1 | Lane 7 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x264 | w1 | Lane 8 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x265 | w1 | Lane 9 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x266 | w1 | Lane 10 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x267 | w1 | Lane 11 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x268 | w1 | Lane 12 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x269 | w1 | Lane 13 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x26A | w1 | Lane 14 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x26B | w1 | Lane 15 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x26C | w1 | Lane 16 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x26D | w1 | Lane 17 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x26E | w1 | Lane 18 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x26F | w1 | Lane 19 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |

## Setup →  Gen3 Root Port Preset value for each Lane

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x9C | w1 | Lane 0 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x9D | w1 | Lane 1 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x9E | w1 | Lane 2 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x9F | w1 | Lane 3 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA0 | w1 | Lane 4 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA1 | w1 | Lane 5 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA2 | w1 | Lane 6 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0xA3 | w1 | Lane 7 | 8 (0x8) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x248 | w1 | Lane 0 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x249 | w1 | Lane 1 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x24A | w1 | Lane 2 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x24B | w1 | Lane 3 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x24C | w1 | Lane 4 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x24D | w1 | Lane 5 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x24E | w1 | Lane 6 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x24F | w1 | Lane 7 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x250 | w1 | Lane 8 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x251 | w1 | Lane 9 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x252 | w1 | Lane 10 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x253 | w1 | Lane 11 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x254 | w1 | Lane 12 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x255 | w1 | Lane 13 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x256 | w1 | Lane 14 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x257 | w1 | Lane 15 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x258 | w1 | Lane 16 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x259 | w1 | Lane 17 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x25A | w1 | Lane 18 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x25B | w1 | Lane 19 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |

## Setup →  Gen4 Endpoint Hint value for each Lane

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x2AC | w1 | Lane 0 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2AD | w1 | Lane 1 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2AE | w1 | Lane 2 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2AF | w1 | Lane 3 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B0 | w1 | Lane 4 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B1 | w1 | Lane 5 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B2 | w1 | Lane 6 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B3 | w1 | Lane 7 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B4 | w1 | Lane 8 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B5 | w1 | Lane 9 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B6 | w1 | Lane 10 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B7 | w1 | Lane 11 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B8 | w1 | Lane 12 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2B9 | w1 | Lane 13 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2BA | w1 | Lane 14 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2BB | w1 | Lane 15 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2BC | w1 | Lane 16 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2BD | w1 | Lane 17 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2BE | w1 | Lane 18 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |
| SaSetup | 0x2BF | w1 | Lane 19 | 2 (0x2) | Min=0; Max=6; Step=1 | NO |

## Setup →  Gen4 Endpoint Preset value for each Lane

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x298 | w1 | Lane 0 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x299 | w1 | Lane 1 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x29A | w1 | Lane 2 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x29B | w1 | Lane 3 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x29C | w1 | Lane 4 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x29D | w1 | Lane 5 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x29E | w1 | Lane 6 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x29F | w1 | Lane 7 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A0 | w1 | Lane 8 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A1 | w1 | Lane 9 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A2 | w1 | Lane 10 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A3 | w1 | Lane 11 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A4 | w1 | Lane 12 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A5 | w1 | Lane 13 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A6 | w1 | Lane 14 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A7 | w1 | Lane 15 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A8 | w1 | Lane 16 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2A9 | w1 | Lane 17 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2AA | w1 | Lane 18 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x2AB | w1 | Lane 19 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |

## Setup →  Gen4 Root Port Preset value for each Lane

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x284 | w1 | Lane 0 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x285 | w1 | Lane 1 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x286 | w1 | Lane 2 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x287 | w1 | Lane 3 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x288 | w1 | Lane 4 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x289 | w1 | Lane 5 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x28A | w1 | Lane 6 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x28B | w1 | Lane 7 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x28C | w1 | Lane 8 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x28D | w1 | Lane 9 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x28E | w1 | Lane 10 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x28F | w1 | Lane 11 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x290 | w1 | Lane 12 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x291 | w1 | Lane 13 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x292 | w1 | Lane 14 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x293 | w1 | Lane 15 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x294 | w1 | Lane 16 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x295 | w1 | Lane 17 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x296 | w1 | Lane 18 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |
| SaSetup | 0x297 | w1 | Lane 19 | 7 (0x7) | Min=0; Max=9; Step=1 | NO |

## Setup →  ITBT Root Port 0 Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x707 | w1 | ITBT Root Port 0 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x70D | w1 | Extra Bus Reserved | 42 (0x2A) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x713 | w2 | Reserved Memory | 194 (0xC2) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x71F | w1 | Memory Alignment | 25 (0x19) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x725 | w2 | Reserved PMemory | 448 (0x1C0) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x731 | w1 | PMemory Alignment | 28 (0x1C) | Min=0; Max=31; Step=1 | NO |

## Setup →  ITBT Root Port 1 Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x708 | w1 | ITBT Root Port 1 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x70E | w1 | Extra Bus Reserved | 42 (0x2A) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x715 | w2 | Reserved Memory | 194 (0xC2) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x720 | w1 | Memory Alignment | 25 (0x19) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x727 | w2 | Reserved PMemory | 448 (0x1C0) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x732 | w1 | PMemory Alignment | 28 (0x1C) | Min=0; Max=31; Step=1 | NO |

## Setup →  ITBT Root Port 2 Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x709 | w1 | ITBT Root Port 2 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x70F | w1 | Extra Bus Reserved | 42 (0x2A) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x717 | w2 | Reserved Memory | 194 (0xC2) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x721 | w1 | Memory Alignment | 25 (0x19) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x729 | w2 | Reserved PMemory | 448 (0x1C0) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x733 | w1 | PMemory Alignment | 28 (0x1C) | Min=0; Max=31; Step=1 | NO |

## Setup →  ITBT Root Port 3 Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x70A | w1 | ITBT Root Port 3 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x710 | w1 | Extra Bus Reserved | 42 (0x2A) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x719 | w2 | Reserved Memory | 194 (0xC2) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x722 | w1 | Memory Alignment | 25 (0x19) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x72B | w2 | Reserved PMemory | 448 (0x1C0) | Min=1; Max=4096; Step=1 | NO |
| Setup | 0x734 | w1 | PMemory Alignment | 28 (0x1C) | Min=0; Max=31; Step=1 | NO |

## Setup → (sin formulario)

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA0F | w1 | Bits per second | 115200 (7) | 9600=3; 19200=4; 38400=5; 57600=6; 115200=7 | NO |
| Setup | 0xA10 | w1 | Data Bits | 8 (8) | 7=7; 8=8 | NO |
| Setup | 0xA11 | w1 | Parity | None (1) | None=1; Even=2; Odd=3; Mark=4; Space=5 | NO |
| Setup | 0xA12 | w1 | Stop Bits | 1 (1) | 1=1; 2=3 | NO |
| Setup | 0xA13 | w1 | Flow Control | None (0) | None=0; Hardware RTS/CTS=1 | NO |
| Setup | 0xA15 | w1 | Terminal Type | ANSI (3) | VT100=0; VT100+=1; VT-UTF8=2; ANSI=3 | NO |
| Setup | 0xA16 | w1 | VT-UTF8 Combo Key Support | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA17 | w1 | Recorder Mode | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA18 | w1 | Resolution 100x31 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA1A | w1 | Putty KeyPad | VT100 (1) | VT100=1; LINUX=2; XTERMR6=4; SCO=8; ESCN=16; VT400=32 | NO |

## Setup → 2LM setup menu

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x118 | w1 | Select Boot Mode | 1LM (0) | 1LM=0*; 2LM=1 | NO |
| SaSetup | 0x119 | w1 | MFVC WRR ARBITRATION | Default VC1 (0) | Default VC1=0*; Program phases=1 | NO |
| SaSetup | 0x11A | w1 | Boot Time Zero Memory Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x11B | w1 | VC ARB Table0 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x11C | w1 | VC ARB Table1 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x11D | w1 | VC ARB Table2 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x11E | w1 | VC ARB Table3 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x11F | w1 | VC ARB Table4 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x120 | w1 | VC ARB Table5 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x121 | w1 | VC ARB Table6 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x122 | w1 | VC ARB Table7 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x123 | w1 | VC ARB Table8 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x124 | w1 | VC ARB Table9 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x125 | w1 | VC ARB Table10 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x126 | w1 | VC ARB Table11 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x127 | w1 | VC ARB Table12 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x128 | w1 | VC ARB Table13 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x129 | w1 | VC ARB Table14 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x12A | w1 | VC ARB Table15 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x12B | w1 | Set Hw Parameters | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x12C | w2 | LTR L1.2 Threshold Value | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x12E | w1 | LTR L1.2 Threshold Scale | 0 (0x0) | Min=0; Max=5; Step=1 | NO |
| SaSetup | 0x12F | w1 | system power state | 0 (0x0) | Min=0; Max=3; Step=1 | NO |
| SaSetup | 0x130 | w1 | Media Death Notification | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x131 | w1 | Health Log Notification | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x132 | w1 | Temp crosses below TempThrottle Notification | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x133 | w1 | Temp crosses above TempThrottle Notification | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x134 | w1 | Missing Commit Bit Notification | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x135 | w1 | NVMe Hold Disable Bit | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x389 | w1 | Dynamic Persistent Memory | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → ACPI D3Cold settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x637 | w1 | ACPI D3Cold Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x638 | w1 | PCIE Slot 5 Device Power-on delay in ms | 100 (0x64) | Min=0; Max=200; Step=16 | NO |
| Setup | 0x639 | w1 | USB Port 1 | Disabled (0) | High Speed=1; Super Speed=2; Disabled=0* | NO |
| Setup | 0x63A | w1 | USB Port 2 | Disabled (0) | Disabled=0*; High Speed=1; Super Speed=2; Super Speed WWAN=4 | NO |
| Setup | 0x63B | w2 | Audio Delay | 200 (0xC8) | Min=0; Max=1000; Step=16 | NO |
| Setup | 0x63D | w2 | TouchPad | 68 (0x44) | Min=0; Max=1000; Step=16 | NO |
| Setup | 0x63F | w2 | TouchPanel | 68 (0x44) | Min=0; Max=1000; Step=16 | NO |
| Setup | 0x641 | w2 | SensorHub | 68 (0x44) | Min=0; Max=1000; Step=16 | NO |
| Setup | 0x643 | w2 | VR Ramp up delay | 16 (0x10) | Min=0; Max=100; Step=16 | NO |
| Setup | 0x645 | w1 | P-state Capping | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x647 | w1 | ZPODD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x648 | w1 | WWAN | D3/L2 (3) | Disabled=0; D0/L1.2=1; D3/L2=3* | NO |
| Setup | 0x649 | w1 | Sata Port 0 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x64A | w1 | Sata Port 1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x64B | w1 | Sata Port 2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x64C | w1 | Sata Port 3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x64D | w1 | Sata Port 4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x64E | w1 | Sata Port 5 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x650 | w1 | PCIe Remapped CR1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x651 | w1 | PCIe Remapped CR2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x652 | w1 | PCIe Remapped CR3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x8D3 | w1 | Bluetooth | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → ACPI Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x98F | w1 | Enable ACPI Auto Configuration | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x990 | w2 | ACPI Sleep State | S3 (Suspend to RAM) (2) | Suspend Disabled=0; S3 (Suspend to RAM)=2 | NO |
| Setup | 0x992 | w1 | Enable Hibernation | Enabled (1) | Disabled=0; Enabled=1 | NO |

## Setup → AMI Graphic Output Protocol Policy

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0* | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1 | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1; Unknown Device=2 | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1; Unknown Device=2; Unknown Device=3 | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1; Unknown Device=2; Unknown Device=3; Unknown Device=4 | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1; Unknown Device=2; Unknown Device=3; Unknown Device=4; Unknown Device=5 | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1; Unknown Device=2; Unknown Device=3; Unknown Device=4; Unknown Device=5; Unknown Device=6 | NO |
| Setup | 0xA2D | w1 | Output Select | Unknown Device (0) | Unknown Device=0*; Unknown Device=1; Unknown Device=2; Unknown Device=3; Unknown Device=4; Unknown Device=5; Unknown Device=6; Unknown Device=7 | NO |
| Setup | 0xA2E | w4 | Brightness Setting | 51 (0x33) | Min=0; Max=4294967295; Step=1 | NO |
| Setup | 0xA32 | w1 | BIST Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → AMT Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| MeSetup | 0x1E | w1 | USB Provisioning of AMT | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| MeSetup | 0x30 | w1 | MAC Pass Through | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → AMT Options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA15 | w1 | SOL Terminal Emulation Mode | ANSI (3) | VT100=0; ANSI=3* | NO |
| Setup | 0xA9A | w1 | USB Key Provisioning Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0xA9B | w1 | Unconfigure AMT on next boot | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA9C | w1 | Firmware Progress Event Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0xA9D | w1 | Initiate Intel CIRA | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → ASF Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| MeSetup | 0x1F | w1 | PET Progress | Disabled (0) | Disabled=0; Enabled=1* | SI |
| MeSetup | 0x20 | w1 | ASF Sensors Table | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| MeSetup | 0x21 | w1 | WatchDog | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| MeSetup | 0x22 | w2 | OS Timer | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| MeSetup | 0x24 | w2 | BIOS Timer | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |

## Setup → Advanced Debug Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x8 | w1 | JTAG C10 Power Gate | Enabled (0) | Disabled=1; Enabled=0* | NO |
| CpuSetup | 0xE2 | w1 | CPU Run Control | No Change (2) | Disabled=0; Enabled=1; No Change=2* | NO |
| CpuSetup | 0xE3 | w1 | CPU Run Control Lock | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xF2 | w1 | Processor Trace OutPut Scheme | Single Range Output (0) | Single Range Output=0*; ToPA Output=1 | NO |
| CpuSetup | 0xF3 | w1 | Processor trace memory allocation | Disabled (255) | Disabled=255*; 4KB=0; 8KB=1; 16KB=2; 32KB=3; 64KB=4; 128KB=5; 256KB=6; 512KB=7; 1MB=8; 2MB=9; 4MB=10; 8MB=11; 16MB=12; 32MB=13; 64MB=14; 128MB=15 | NO |
| CpuSetup | 0xF4 | w1 | Processor trace | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0xF6 | w1 | Three Strike Counter | Enabled (0) | Disabled=1; Enabled=0* | NO |
| CpuSetup | 0x19C | w1 | SMM Processor Trace | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x208 | w1 | CrashLog GPRs | Disabled (0) | Disabled=0*; Enabled=1; Gprs Enabled, Smm Gprs Disabled=2 | NO |
| MeSetupStorage | 0xA | w1 | Delayed Authentication Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA | w1 | USB3 Type-C UFP2DFP Kernel/Platform Debug Support | No Change (2) | Disabled=0; Enabled=1; No Change=2* | NO |
| PchSetup | 0xB | w1 | USB Overcurrent Override for DbC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x65C | w1 | PCH Trace Hub Enable Mode | Disabled (0) | Disabled=0*; Target Debugger=1; Host Debugger=2 | NO |
| PchSetup | 0x65D | w1 | PCH TH Mem Buffer Size 0 | 8MB (2) | None/OS=0; 1MB=1; 8MB=2*; 64MB=3; 128MB=4; 256MB=5; 512MB=6 | NO |
| PchSetup | 0x65E | w1 | PCH TH Mem Buffer Size 1 | 8MB (2) | None/OS=0; 1MB=1; 8MB=2*; 64MB=3; 128MB=4; 256MB=5; 512MB=6 | NO |
| PchSetup | 0x684 | w1 | DCI Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x685 | w1 | USB DbC Enable Mode | No Change (4) | Disabled=0; USB2=1; USB3=2; Both=3; No Change=4* | NO |
| PchSetup | 0x686 | w1 | Enable DCI ModPHY Power Gate | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| PchSetup | 0x687 | w1 | PMC Debug Message Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x8E | w1 | CPU Trace Hub Enable Mode | Disabled (0) | Disabled=0*; Target Debugger=1; Host Debugger=2 | NO |
| SaSetup | 0x8F | w1 | CPU TH Mem Buffer Size 0 | 8MB (2) | None/OS=0; 1MB=1; 8MB=2*; 64MB=3; 128MB=4; 256MB=5; 512MB=6 | NO |
| SaSetup | 0x90 | w1 | CPU TH Mem Buffer Size 1 | 8MB (2) | None/OS=0; 1MB=1; 8MB=2*; 64MB=3; 128MB=4; 256MB=5; 512MB=6 | NO |
| Setup | 0x790 | w1 | CrashLog Feature | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x791 | w1 | CrashLog On All Reset | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x905 | w1 | CrashLog Clear Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → BCLK Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x17F | w4 | BCLK RFI Frequency - SAGV Low | 0 (0x0) | Min=0; Max=10000; Step=1 | NO |
| CpuSetup | 0x183 | w4 | BCLK RFI Frequency - SAGV Mid | 0 (0x0) | Min=0; Max=10000; Step=1 | NO |
| CpuSetup | 0x187 | w4 | BCLK RFI Frequency - SAGV High | 0 (0x0) | Min=0; Max=10000; Step=1 | NO |
| CpuSetup | 0x18B | w4 | BCLK RFI Frequency - SAGV Max | 0 (0x0) | Min=0; Max=10000; Step=1 | NO |
| CpuSetup | 0x18F | w1 | BCLK Spread | Enabled (1) | Disabled=0; Enabled=1* | NO |
| IccAdvancedSetupDataVar | 0x0 | w2 | Clock Frequency | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| IccAdvancedSetupDataVar | 0x2 | w1 | Spread % | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| IccAdvancedSetupDataVar | 0x3 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| IccAdvancedSetupDataVar | 0x4 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| IccAdvancedSetupDataVar | 0x5 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| IccAdvancedSetupDataVar | 0x6 | w1 | ICC Profile | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| IccAdvancedSetupDataVar | 0x7 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| SaSetup | 0x211 | w1 | Bclk Change Permanent | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x212 | w1 | Bclk Change w/o Reset | Real Time change (0) | Real Time change=0*; Permanent, no warm reset=1 | NO |
| Setup | 0x747 | w1 | ICC PLL Shutdown | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x7A3 | w1 | BCLK Source Config | CPU BCLK (0) | CPU BCLK=0*; PCH BCLK=1 | NO |

## Setup → BIOS Guard

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0xE1 | w1 | Enable Tools Interface | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Boot

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| AMITSESetup | 0x40 | w1 | Quiet Boot | Enabled (1) | Disabled=0; Enabled=1 | NO |
| BootOrder | 0x0 | w2 | Boot Option #%d | 0x4 (4) | =0; =1 |  |
| Setup | 0x0 | w1 | Bootup NumLock State | On (1) | On=1; Off=0 | NO |
| Timeout | 0x0 | w2 | Setup Prompt Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |

## Setup → Boot Options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA3F | w1 | CD-ROM Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0xA40 | w1 | Floppy Boot | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0xA41 | w1 | USB Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0xA42 | w1 | Network Boot | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0xA43 | w1 | Network Boot Protocol | IPv4+IPv6 (UEFI) (3) | IPv4 (UEFI)=1; IPv6 (UEFI)=2; IPv4+IPv6 (UEFI)=3* | NO |
| Setup | 0xA44 | w1 | Legacy Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0xA45 | w1 | Secure Boot | Disabled (0) | Enabled=1; Disabled=0* | NO |
| Setup | 0xA47 | w2 | (sin nombre) | HP Boot Option 0 (0) | HP Boot Option 0=0*; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4; HP Boot Option 5=5 | NO |
| Setup | 0xA49 | w2 | (sin nombre) | HP Boot Option 1 (1) | HP Boot Option 0=0; HP Boot Option 1=1*; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4; HP Boot Option 5=5 | NO |
| Setup | 0xA4B | w2 | (sin nombre) | HP Boot Option 2 (2) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2*; HP Boot Option 3=3; HP Boot Option 4=4; HP Boot Option 5=5 | NO |
| Setup | 0xA4D | w2 | (sin nombre) | HP Boot Option 3 (3) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3*; HP Boot Option 4=4; HP Boot Option 5=5 | NO |
| Setup | 0xA4F | w2 | (sin nombre) | HP Boot Option 4 (4) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4*; HP Boot Option 5=5 | NO |
| Setup | 0xA51 | w2 | (sin nombre) | HP Boot Option 5 (5) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4; HP Boot Option 5=5* | NO |
| Setup | 0xA6F | w2 | (sin nombre) | HP Boot Option 0 (0) | HP Boot Option 0=0*; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4 | NO |
| Setup | 0xA71 | w2 | (sin nombre) | HP Boot Option 1 (1) | HP Boot Option 0=0; HP Boot Option 1=1*; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4 | NO |
| Setup | 0xA73 | w2 | (sin nombre) | HP Boot Option 2 (2) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2*; HP Boot Option 3=3; HP Boot Option 4=4 | NO |
| Setup | 0xA75 | w2 | (sin nombre) | HP Boot Option 3 (3) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3*; HP Boot Option 4=4 | NO |
| Setup | 0xA77 | w2 | (sin nombre) | HP Boot Option 4 (4) | HP Boot Option 0=0; HP Boot Option 1=1; HP Boot Option 2=2; HP Boot Option 3=3; HP Boot Option 4=4* | NO |
| Timeout | 0x0 | w2 | POST HotKey Delay (sec) | 0 (0) | 0=0*; 5=5; 10=10; 15=15; 20=20 | NO |

## Setup → Built-In Device Options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| ALCSetup | 0x1 | w1 | Ethernet LAN | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x2 | w1 | Wireless LAN | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x3 | w1 | Bluetooth | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x4 | w1 | External USB Port | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x5 | w1 | Memory Card Slot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x6 | w1 | Integrated Camera | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x7 | w1 | Microphone | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x9 | w1 | ODD | Enabled (1) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x17 | w1 | Restrict USB Devices | Allow all USB devices (0) | Allow all USB devices=0*; Allow only keyboard and mouse=1; Allow all but storage devices and hubs=2 | NO |
| ALCSetup | 0x19 | w1 | SATA 2.5 HDD | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x119 | w1 | ASPM Mode | Disabled (0) | Disabled=0; Auto=2* | SI |

## Setup → CIRA Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| MeSetup | 0x1C | w1 | Initiate Intel CIRA | Disabled (0) | Disabled=0; Enabled=1 | NO |
| MeSetup | 0x1D | w1 | CIRA Timeout | 0 (0x0) | Min=0; Max=255; Step=1 | NO |

## Setup → CPU - Power Management Control

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x9 | w1 | Intel(R) SpeedStep(tm) | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xA | w1 | Race To Halt (RTH) | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xB | w1 | Intel(R) Speed Shift Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xC | w1 | Intel(R) Turbo Boost Max Technology 3.0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xE | w1 | Per Core P State OS control mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xF | w1 | HwP Autonomous Per Core P State | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x10 | w1 | HwP Autonomous EPP Grouping | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x11 | w1 | EPB override over PECI | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x12 | w1 | HwP Fast MSR Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x13 | w1 | Boot performance mode | Turbo Performance (2) | Max Battery=0; Max Non-Turbo Performance=1; Turbo Performance=2 | NO |
| CpuSetup | 0x14 | w1 | C states | Enabled (1) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x15 | w1 | Enhanced C-states | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x16 | w1 | Turbo Mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x2A | w1 | Power Limit 4 Override | Enabled (1) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x2B | w4 | Power Limit 4 | 48000 (0xBB80) | Min=0; Max=1023875; Step=125 | SI |
| CpuSetup | 0x2F | w1 | Power Limit 4 Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x31 | w1 | Platform PL1 Enable | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| CpuSetup | 0x32 | w4 | Platform PL1 Power | 28000 (0x6D60) | Min=0; Max=4095875; Step=125 | SI |
| CpuSetup | 0x36 | w1 | Platform PL1 Time Window | 0 (0) | 0=0*; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6; 7=7; 8=8; 10=10; 12=12; 14=14; 16=16; 20=20; 24=24; 28=28; 32=32; 40=40; 48=48; 56=56; 64=64; 80=80; 96=96; 112=112; 128=128 | NO |
| CpuSetup | 0x37 | w1 | Platform PL2 Enable | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| CpuSetup | 0x38 | w4 | Platform PL2 Power | 35000 (0x88B8) | Min=0; Max=4095875; Step=125 | NO |
| CpuSetup | 0x3D | w1 | CState Pre-Wake | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x3E | w1 | C-State Auto Demotion | C1 (1) | Disabled=0; C1=1* | NO |
| CpuSetup | 0x3F | w1 | C-State Un-demotion | C1 (1) | Disabled=0; C1=1* | NO |
| CpuSetup | 0x40 | w1 | Package C-State Demotion | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x41 | w1 | Package C-State Un-demotion | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x42 | w1 | Thermal Monitor | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x47 | w1 | Timed MWAIT | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x48 | w1 | IO MWAIT Redirection | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x49 | w1 | Interrupt Redirection Mode Selection | Fixed Priority (0) | Fixed Priority=0*; Round robin=1; Hash Vector=2; No Change=7 | NO |
| CpuSetup | 0x4A | w1 | HDC Control | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x4B | w1 | Package C State Limit | Auto (255) | C0/C1=0; C2=1; C3=2; C6=3; C7=4; C7S=5; C8=6; C9=7; C10=8; Cpu Default=254; Auto=255 | NO |
| CpuSetup | 0x4C | w1 | Time Unit | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| CpuSetup | 0x4D | w1 | Time Unit | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| CpuSetup | 0x4E | w1 | Time Unit | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| CpuSetup | 0x4F | w1 | Time Unit | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| CpuSetup | 0x50 | w1 | Time Unit | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| CpuSetup | 0x51 | w2 | Latency | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| CpuSetup | 0x53 | w2 | Latency | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| CpuSetup | 0x55 | w2 | Latency | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| CpuSetup | 0x57 | w2 | Latency | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| CpuSetup | 0x59 | w2 | Latency | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| CpuSetup | 0xC7 | w1 | EC Turbo Control Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0xC8 | w1 | AC Brick Capacity | 90W AC Brick (1) | 90W AC Brick=1*; 65W AC Brick=2; 75W AC Brick=3 | NO |
| CpuSetup | 0xC9 | w1 | EC Polling Period | 1 (0x1) | Min=1; Max=255; Step=1 | NO |
| CpuSetup | 0xCA | w1 | EC Guard Band Value | 0 (0x0) | Min=0; Max=20; Step=1 | NO |
| CpuSetup | 0xCB | w1 | EC Algorithm Selection | 1 (0x1) | Min=1; Max=10; Step=1 | NO |
| CpuSetup | 0x244 | w1 | Package C State Limit | 200 (0xC8) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x7F | w1 | Energy Performance Gain | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x80 | w2 | EPG DIMM Idd3N | 26 (0x1A) | Min=0; Max=2000; Step=1 | NO |
| SaSetup | 0x82 | w2 | EPG DIMM Idd3P | 11 (0xB) | Min=0; Max=2000; Step=1 | NO |

## Setup → CPU Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| AmiWrapperSetup | 0x2 | w1 | Limit CPUID Maximum | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x1 | w1 | CPU Flex Ratio Settings | 30 (0x1E) | Min=0; Max=63; Step=0 | SI |
| CpuSetup | 0x3 | w1 | CPU Flex Ratio Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x4 | w1 | PECI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x5 | w1 | Hyper-Threading | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x6 | w1 | Active Processor Cores | All (0) | All=0*; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6; 7=7; 8=8 | NO |
| CpuSetup | 0x7 | w1 | BIST | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0xB9 | w1 | Intel (VMX) Virtualization Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xBA | w1 | AES | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xBB | w1 | MachineCheck | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xBC | w1 | MonitorMWait | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xBD | w2 | DPR Memory Size (MB) | 4 (0x4) | Min=0; Max=255; Step=1 | NO |
| CpuSetup | 0xBF | w1 | Hardware Prefetcher | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xC0 | w1 | Adjacent Cache Line Prefetch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0xC1 | w1 | Intel Trusted Execution Technology | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0xC3 | w1 | Reset AUX Content | No (0) | Yes=1; No=0* | NO |
| CpuSetup | 0xC4 | w1 | Alias Check Request | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0xE5 | w1 | C6DRAM | Enabled (1) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0xF1 | w1 | AP threads Idle Manner | MWAIT Loop (2) | HALT Loop=1; MWAIT Loop=2*; RUN Loop=3 | NO |
| CpuSetup | 0xF7 | w1 | FCLK Frequency for Early Power On | 1GHz (1) | Normal (800Mhz)=0; 1GHz=1; 400MHz=2 | NO |
| CpuSetup | 0x194 | w1 | Total Memory Encryption | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x229 | w1 | AVX | Enabled (0) | Enabled=0*; Disabled=1 | NO |
| CpuSetup | 0x22A | w1 | AVX3 | Enabled (0) | Enabled=0*; Disabled=1 | NO |

## Setup → CPU SMM Enhancement

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x198 | w1 | SMM MSR Save State Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x199 | w1 | SMM Use Delay Indication | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x19A | w1 | SMM Use Block Indication | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x19B | w1 | SMM Use SMM en-US Indication | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → CPU VR Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0xF8 | w1 | PSYS Slope | 0 (0x0) | Min=0; Max=200; Step=1 | NO |

## Setup → Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PlatformLang | 0x0 | w2 | Language | 0x6E65 (28261) | =0; =1 | NO |
| Setup | 0xA3D | w1 | Fan Always On | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0xA3E | w1 | Action Keys Mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0xA97 | w1 | Battery Remaining Time | Enabled (1) | Enabled=1; Disabled=0* | SI |
| Setup | 0xA98 | w1 | Hyper-Threading | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0xA99 | w1 | Virtualization Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0xAA1 | w1 | S4 S5 LAN Wake Support | Enabled (1) | Enabled=1; Disabled=0* | SI |

## Setup → Connectivity Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x67C | w1 | CNVi Mode | Auto Detection (1) | Disable Integrated=0; Auto Detection=1* | NO |
| PchSetup | 0x67D | w1 | BT Core | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| PchSetup | 0x67E | w1 | BT Audio Offload | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x522 | w1 | Discrete Bluetooth Interface | USB (1) | Disabled=0; USB=1*; UART=2 | NO |
| Setup | 0x523 | w1 | BT Interrupt Mode | GPIO Interrupt (0) | GPIO Interrupt=0*; APIC Interrupt=1 | NO |
| Setup | 0x66E | w1 | Advanced settings | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x66F | w1 | Domain Type SPLC 1 | 7 (0x7) | Min=0; Max=20; Step=1 | NO |
| Setup | 0x670 | w2 | Default Power Limit | 65535 (0xFFFF) | Min=1; Max=65535; Step=1 | NO |
| Setup | 0x672 | w4 | Default Time Window | 30000 (0x7530) | Min=1; Max=100000; Step=1 | NO |
| Setup | 0x676 | w1 | TRxDelay_A | 50 (0x32) | Min=1; Max=100; Step=1 | NO |
| Setup | 0x677 | w1 | TRxCableLength_A | 50 (0x32) | Min=1; Max=100; Step=1 | NO |
| Setup | 0x678 | w1 | TRxDelay_B | 50 (0x32) | Min=1; Max=100; Step=1 | NO |
| Setup | 0x679 | w1 | TRxCableLength_B | 50 (0x32) | Min=1; Max=100; Step=1 | NO |
| Setup | 0x67A | w1 | Domain Type | 7 (0x7) | Min=0; Max=100; Step=1 | NO |
| Setup | 0x67B | w2 | Country Identifier | 16720 (0x4150) | Min=1; Max=65535; Step=1 | NO |
| Setup | 0x680 | w1 | WiFi SAR | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x681 | w1 | SAR 2400 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x682 | w1 | SAR 5150-5350 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x683 | w1 | SAR 5350-5470 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x684 | w1 | SAR 5470-5725 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x685 | w1 | SAR 5725-5925 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x686 | w1 | SAR 5945-6165 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x687 | w1 | SAR 6165-6405 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x688 | w1 | SAR 6405-6525 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x689 | w1 | SAR 6525-6705 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x68A | w1 | SAR 6705-6865 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x68B | w1 | WiFi Dynamic SAR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x68C | w1 | Extended SAR Range Sets | No Additional sets (0) | No Additional sets=0*; Set 2=1; Set 3=2; Set 4=3 | NO |
| Setup | 0x68D | w1 | SAR 2400 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x68E | w1 | SAR 5150-5350 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x68F | w1 | SAR 5350-5470 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x690 | w1 | SAR 5470-5725 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x691 | w1 | SAR 5725-5925 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x692 | w1 | SAR 5945-6165 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x693 | w1 | SAR 6165-6405 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x694 | w1 | SAR 6405-6525 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x695 | w1 | SAR 6525-6705 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x696 | w1 | SAR 6705-6865 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x697 | w1 | SAR 2400 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x698 | w1 | SAR 5150-5350 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x699 | w1 | SAR 5350-5470 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x69A | w1 | SAR 5470-5725 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x69B | w1 | SAR 5725-5925 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x69C | w1 | SAR 5945-6165 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x69D | w1 | SAR 6165-6405 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x69E | w1 | SAR 6405-6525 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x69F | w1 | SAR 6525-6705 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A0 | w1 | SAR 6705-6865 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A1 | w1 | SAR 2400 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A2 | w1 | SAR 5150-5350 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A3 | w1 | SAR 5350-5470 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A4 | w1 | SAR 5470-5725 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A5 | w1 | SAR 5725-5925 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A6 | w1 | SAR 5945-6165 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A7 | w1 | SAR 6165-6405 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A8 | w1 | SAR 6405-6525 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6A9 | w1 | SAR 6525-6705 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6AA | w1 | SAR 6705-6865 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6AB | w1 | SAR 2400 MHz Max Allowed for Group 1 (FCC) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6AC | w1 | SAR 2400 MHz Chain A Offset for Group 1 (FCC) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6AD | w1 | SAR 2400 MHz Chain B Offset for Group 1 (FCC) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6AE | w1 | SAR 5200 MHz Max Allowed for Group 1 (FCC) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6AF | w1 | SAR 5200 MHz Chain A Offset for Group 1 (FCC) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B0 | w1 | SAR 5200 MHz Chain B Offset for Group 1 (FCC) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B1 | w1 | SAR 2400 MHz Max Allowed for Group 2 (EU Japan) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B2 | w1 | SAR 2400 MHz Chain A Offset for Group 2 (EU Japan) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B3 | w1 | SAR 2400 MHz Chain B Offset for Group 2 (EU Japan) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B4 | w1 | SAR 5200 MHz Max Allowed for Group 2 (EU Japan) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B5 | w1 | SAR 5200 MHz Chain A Offset for Group 2 (EU Japan) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B6 | w1 | SAR 5200 MHz Chain B Offset for Group 2 (EU Japan) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B7 | w1 | SAR 2400 MHz Max Allowed for Group 3 (ROW) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B8 | w1 | SAR 2400 MHz Chain A Offset for Group 3 (ROW) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6B9 | w1 | SAR 2400 MHz Chain B Offset for Group 3 (ROW) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6BA | w1 | SAR 5200 MHz Max Allowed for Group 3 (ROW) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6BB | w1 | SAR 5200 MHz Chain A Offset for Group 3 (ROW) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6BC | w1 | SAR 5200 MHz Chain B Offset for Group 3 (ROW) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6BD | w1 | Antenna A Current Set | Default OTP table (0) | Default OTP table=0*; Set 1=1; Set 2=2; Set 3=3; Set 4=4 | NO |
| Setup | 0x6BE | w1 | Antenna B Current Set | Default OTP table (0) | Default OTP table=0*; Set 1=1; Set 2=2; Set 3=3; Set 4=4 | NO |
| Setup | 0x6BF | w1 | Bluetooth SAR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6C0 | w1 | Bluetooth SAR BR | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6C1 | w1 | Bluetooth SAR EDR2 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6C2 | w1 | Bluetooth SAR EDR3 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6C3 | w1 | Bluetooth SAR LE | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6C4 | w1 | Bluetooth SAR LE 2Mhz | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6C5 | w1 | Bluetooth SAR LE LR | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x6C6 | w1 | Switched Antenna Diversity Selection | Diversity (2) | Antenna1=0; Antenna2=1; Diversity=2*; Diversity Antenna1=3; Diversity Antenna2=4 | NO |
| Setup | 0x6C7 | w1 | CoExistence Manager | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6C8 | w1 | Preboot BLE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6C9 | w2 | BLE Reconnection Delay | 100 (0x64) | Min=0; Max=1000; Step=1 | NO |
| Setup | 0x8D5 | w1 | External 32kHz Clock | Not Valid (0) | Not Valid=0*; Valid=1 | NO |
| Setup | 0x8D6 | w1 | Wifi ANT Gain control | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x8D7 | w1 | ANT Gain 2400MHz Chain A | 24 (0x18) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8D8 | w1 | ANT Gain 5150MHz-5350MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8D9 | w1 | Ant Gain 5350MHz-5470MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8DA | w1 | Ant Gain 5470MHz-5725MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8DB | w1 | Ant Gain 5725MHZ-5945MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8DC | w1 | Ant Gain 2400MHz Chain B | 24 (0x18) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8DD | w1 | Ant Gain 5150MHz-5350MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8DE | w1 | Ant Gain 5350MHz-5470MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8DF | w1 | Ant Gain 5470MHz-5725MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8E0 | w1 | Ant Gain 5725MHZ-5945MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x8FA | w1 | Disable SRD Active Channels | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| Setup | 0x8FB | w1 | Supported Indonesia 5.15-5.35 GHz Band | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| Setup | 0x907 | w4 | Ultra High Band Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x90B | w1 | SAR 6865-7105 MHz Set1 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x90C | w1 | SAR 2400 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x90D | w1 | SAR 5150-5350 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x90E | w1 | SAR 5350-5470 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x90F | w1 | SAR 5470-5725 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x910 | w1 | SAR 5725-5925 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x911 | w1 | SAR 5945-6165 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x912 | w1 | SAR 6165-6405 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x913 | w1 | SAR 6405-6525 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x914 | w1 | SAR 6525-6705 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x915 | w1 | SAR 6705-6865 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x916 | w1 | SAR 6865-7105 MHz Set1 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x917 | w1 | SAR 6865-7105 MHz Set2 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x918 | w1 | SAR 2400 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x919 | w1 | SAR 5150-5350 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x91A | w1 | SAR 5350-5470 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x91B | w1 | SAR 5470-5725 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x91C | w1 | SAR 5725-5925 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x91D | w1 | SAR 5945-6165 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x91E | w1 | SAR 6165-6405 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x91F | w1 | SAR 6405-6525 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x920 | w1 | SAR 6525-6705 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x921 | w1 | SAR 6705-6865 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x922 | w1 | SAR 6865-7105 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x923 | w1 | SAR 6865-7105 MHz Set3 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x924 | w1 | SAR 2400 MHz Set3 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x925 | w1 | SAR 5150-5350 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x926 | w1 | SAR 5350-5470 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x927 | w1 | SAR 5470-5725 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x928 | w1 | SAR 5725-5925 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x929 | w1 | SAR 5945-6165 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x92A | w1 | SAR 6165-6405 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x92B | w1 | SAR 6405-6525 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x92C | w1 | SAR 6525-6705 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x92D | w1 | SAR 6705-6865 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x92E | w1 | SAR 6865-7105 MHz Set2 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x92F | w1 | SAR 6865-7105 MHz Set4 Chain A | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x930 | w1 | SAR 2400 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x931 | w1 | SAR 5150-5350 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x932 | w1 | SAR 5350-5470 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x933 | w1 | SAR 5470-5725 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x934 | w1 | SAR 5725-5925 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x935 | w1 | SAR 5945-6165 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x936 | w1 | SAR 6165-6405 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x937 | w1 | SAR 6405-6525 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x938 | w1 | SAR 6525-6705 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x939 | w1 | SAR 6705-6865 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x93A | w1 | SAR 6865-7105 MHz Set4 Chain B | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x93B | w1 | Ant Gain 5945MHZ-6165MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x93C | w1 | Ant Gain 6165MHZ-6405MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x93D | w1 | Ant Gain 6405MHZ-6525MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x93E | w1 | Ant Gain 6525MHZ-6705MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x93F | w1 | Ant Gain 6705MHZ-6865MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x940 | w1 | Ant Gain 6865MHZ-7105MHz Chain A | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x941 | w1 | Ant Gain 5945MHZ-6165MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x942 | w1 | Ant Gain 6165MHZ-6405MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x943 | w1 | Ant Gain 6405MHZ-6525MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x944 | w1 | Ant Gain 6525MHZ-6705MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x945 | w1 | Ant Gain 6705MHZ-6865MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x946 | w1 | Ant Gain 6865MHZ-7105MHz Chain B | 40 (0x28) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x947 | w1 | SAR 6000-7000 MHz Max Allowed for Group 1 (FCC) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x948 | w1 | SAR 6000-7000 MHz Chain A Offset for Group 1 (FCC) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x949 | w1 | SAR 6000-7000 MHz Chain B Offset for Group 1 (FCC) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x94A | w1 | SAR 6000-7000 MHz Max Allowed for Group 2 (EU Japan) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x94B | w1 | SAR 6000-7000 Chain A Offset for Group 2 (EU Japan) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x94C | w1 | SAR 6000-7000 MHz Chain B Offset for Group 2 (EU Japan) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x94D | w1 | SAR 6000-7000 MHz Max Allowed for Group 3 (ROW) | 255 (0xFF) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x94E | w1 | SAR 6000-7000 MHz Chain A Offset for Group 3 (ROW) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x94F | w1 | SAR 6000-7000 MHz Chain B Offset for Group 3 (ROW) | 0 (0x0) | Min=0; Max=255; Step=1 | NO |

## Setup → Console Redirection Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA1D | w1 | Out-of-Band Mgmt Port |  (0) | =0* | NO |
| Setup | 0xA1E | w1 | Terminal Type EMS | VT-UTF8 (2) | VT100=0; VT100+=1; VT-UTF8=2; ANSI=3 | NO |
| Setup | 0xA1F | w1 | Bits per second EMS | 115200 (7) | 9600=3; 19200=4; 57600=6; 115200=7 | NO |
| Setup | 0xA20 | w1 | Flow Control EMS | None (0) | None=0; Hardware RTS/CTS=1; Software Xon/Xoff=2 | NO |

## Setup → Control Logic options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x74 | w1 | Control Logic Type | PMIC_TPS68470 (2) | Discrete=1; PMIC_TPS68470=2*; PMIC_UP6641=3; PMIC_USER0=253; PMIC_USER1=254 | NO |
| Setup | 0x75 | w1 | CRD Version | CRD-G2 (80) | PTC=16; CRD-D=32; CRD-G=48; Kilshon-PPV=64; CRD-G2=80* | NO |
| Setup | 0x76 | w4 | Input Clock | 20 MHz (16) | 20 MHz=16*; 24 MHz=32; 26 MHz=48; 19.2 MHz=64 | NO |
| Setup | 0x7A | w1 | PCH Clock Source | IMGCLKOUT_0 (0) | IMGCLKOUT_0=0*; IMGCLKOUT_1=1; IMGCLKOUT_2=2; IMGCLKOUT_3=3; IMGCLKOUT_4=4 | NO |
| Setup | 0x7B | w1 | Number of GPIO Pins | 0 (0x0) | Min=0; Max=4; Step=1 | NO |
| Setup | 0x7C | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x7D | w2 | I2C Address | 77 (0x4D) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x7F | w1 | PMIC Flash Panel | Back (41) | Front=33; Back=41* | NO |
| Setup | 0x80 | w1 | WLED1 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x81 | w1 | WLED1 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0x82 | w1 | WLED2 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x83 | w1 | WLED2 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0x84 | w1 | SubPlatformId | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x85 | w1 | WLED1 Type | White Led (1) | Disabled=0; White Led=1*; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x86 | w1 | WLED2 Type | IR Led (3) | Disabled=0; White Led=1; Warm Led=2; IR Led=3*; Xeon Led=4 | NO |
| Setup | 0x87 | w1 | Group Pad Number | 22 (0x16) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x88 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x89 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x8A | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x8B | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x8C | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x8D | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x8E | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x8F | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x90 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x91 | w1 | Function | Clock_En (12) | Reset=0; Power_En=11; Clock_En=12*; pLED_En=13 | NO |
| Setup | 0x92 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x93 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x94 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x95 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x96 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x97 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x98 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x99 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x9A | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x9B | w1 | Control Logic Type | Discrete (1) | Discrete=1*; PMIC_TPS68470=2; PMIC_UP6641=3; PMIC_USER0=253; PMIC_USER1=254 | NO |
| Setup | 0x9C | w1 | CRD Version | CRD-D (32) | PTC=16; CRD-D=32*; CRD-G=48; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x9D | w4 | Input Clock | 20 MHz (16) | 20 MHz=16*; 24 MHz=32; 26 MHz=48; 19.2 MHz=64 | NO |
| Setup | 0xA1 | w1 | PCH Clock Source | IMGCLKOUT_2 (2) | IMGCLKOUT_0=0; IMGCLKOUT_1=1; IMGCLKOUT_2=2*; IMGCLKOUT_3=3; IMGCLKOUT_4=4 | NO |
| Setup | 0xA2 | w1 | Number of GPIO Pins | 2 (0x2) | Min=0; Max=4; Step=1 | NO |
| Setup | 0xA3 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0xA4 | w2 | I2C Address | 73 (0x49) | Min=0; Max=127; Step=1 | NO |
| Setup | 0xA6 | w1 | PMIC Flash Panel | Back (41) | Front=33; Back=41* | NO |
| Setup | 0xA7 | w1 | WLED1 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0xA8 | w1 | WLED1 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0xA9 | w1 | WLED2 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0xAA | w1 | WLED2 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0xAB | w1 | SubPlatformId | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| Setup | 0xAC | w1 | WLED1 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0xAD | w1 | WLED2 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0xAE | w1 | Group Pad Number | 13 (0xD) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xAF | w1 | Group Pad Number | 15 (0xF) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xB0 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xB1 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xB2 | w1 | Group Number | H (7) | A=2; B=0; C=11; D=8; E=14; F=12; H=7*; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xB3 | w1 | Group Number | H (7) | A=2; B=0; C=11; D=8; E=14; F=12; H=7*; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xB4 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xB5 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xB6 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xB7 | w1 | Function | Power_En (11) | Reset=0; Power_En=11*; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xB8 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xB9 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xBA | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xBB | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xBC | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xBD | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xBE | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xBF | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xC0 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xC1 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xC2 | w1 | Control Logic Type | PMIC_TPS68470 (2) | Discrete=1; PMIC_TPS68470=2*; PMIC_UP6641=3; PMIC_USER0=253; PMIC_USER1=254 | NO |
| Setup | 0xC3 | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0xC4 | w4 | Input Clock | 20 MHz (16) | 20 MHz=16*; 24 MHz=32; 26 MHz=48; 19.2 MHz=64 | NO |
| Setup | 0xC8 | w1 | PCH Clock Source | IMGCLKOUT_0 (0) | IMGCLKOUT_0=0*; IMGCLKOUT_1=1; IMGCLKOUT_2=2; IMGCLKOUT_3=3; IMGCLKOUT_4=4 | NO |
| Setup | 0xC9 | w1 | Number of GPIO Pins | 2 (0x2) | Min=0; Max=4; Step=1 | NO |
| Setup | 0xCA | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0xCB | w2 | I2C Address | 73 (0x49) | Min=0; Max=127; Step=1 | NO |
| Setup | 0xCD | w1 | PMIC Flash Panel | Back (41) | Front=33; Back=41* | NO |
| Setup | 0xCE | w1 | WLED1 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0xCF | w1 | WLED1 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0xD0 | w1 | WLED2 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0xD1 | w1 | WLED2 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0xD2 | w1 | SubPlatformId | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| Setup | 0xD3 | w1 | WLED1 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0xD4 | w1 | WLED2 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0xD5 | w1 | Group Pad Number | 22 (0x16) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xD6 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xD7 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xD8 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xD9 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xDA | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xDB | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xDC | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0xDD | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xDE | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xDF | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xE0 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0xE1 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE2 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE3 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE4 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE5 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE6 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE7 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE8 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0xE9 | w1 | Control Logic Type | PMIC_TPS68470 (2) | Discrete=1; PMIC_TPS68470=2*; PMIC_UP6641=3; PMIC_USER0=253; PMIC_USER1=254 | NO |
| Setup | 0xEA | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0xEB | w4 | Input Clock | 20 MHz (16) | 20 MHz=16*; 24 MHz=32; 26 MHz=48; 19.2 MHz=64 | NO |
| Setup | 0xEF | w1 | PCH Clock Source | IMGCLKOUT_0 (0) | IMGCLKOUT_0=0*; IMGCLKOUT_1=1; IMGCLKOUT_2=2; IMGCLKOUT_3=3; IMGCLKOUT_4=4 | NO |
| Setup | 0xF0 | w1 | Number of GPIO Pins | 2 (0x2) | Min=0; Max=4; Step=1 | NO |
| Setup | 0xF1 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0xF2 | w2 | I2C Address | 73 (0x49) | Min=0; Max=127; Step=1 | NO |
| Setup | 0xF4 | w1 | PMIC Flash Panel | Back (41) | Front=33; Back=41* | NO |
| Setup | 0xF5 | w1 | WLED1 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0xF6 | w1 | WLED1 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0xF7 | w1 | WLED2 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0xF8 | w1 | WLED2 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0xF9 | w1 | SubPlatformId | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| Setup | 0xFA | w1 | WLED1 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0xFB | w1 | WLED2 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0xFC | w1 | Group Pad Number | 22 (0x16) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xFD | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xFE | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0xFF | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x100 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x101 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x102 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x103 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x104 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x105 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x106 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x107 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x108 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x109 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x10A | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x10B | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x10C | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x10D | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x10E | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x10F | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x110 | w1 | Control Logic Type | PMIC_TPS68470 (2) | Discrete=1; PMIC_TPS68470=2*; PMIC_UP6641=3; PMIC_USER0=253; PMIC_USER1=254 | NO |
| Setup | 0x111 | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x112 | w4 | Input Clock | 20 MHz (16) | 20 MHz=16*; 24 MHz=32; 26 MHz=48; 19.2 MHz=64 | NO |
| Setup | 0x116 | w1 | PCH Clock Source | IMGCLKOUT_0 (0) | IMGCLKOUT_0=0*; IMGCLKOUT_1=1; IMGCLKOUT_2=2; IMGCLKOUT_3=3; IMGCLKOUT_4=4 | NO |
| Setup | 0x117 | w1 | Number of GPIO Pins | 2 (0x2) | Min=0; Max=4; Step=1 | NO |
| Setup | 0x118 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x119 | w2 | I2C Address | 73 (0x49) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x11B | w1 | PMIC Flash Panel | Back (41) | Front=33; Back=41* | NO |
| Setup | 0x11C | w1 | WLED1 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x11D | w1 | WLED1 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0x11E | w1 | WLED2 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x11F | w1 | WLED2 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0x120 | w1 | SubPlatformId | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x121 | w1 | WLED1 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x122 | w1 | WLED2 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x123 | w1 | Group Pad Number | 22 (0x16) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x124 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x125 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x126 | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x127 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x128 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x129 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x12A | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x12B | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x12C | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x12D | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x12E | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x12F | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x130 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x131 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x132 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x133 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x134 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x135 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x136 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x137 | w1 | Control Logic Type | PMIC_TPS68470 (2) | Discrete=1; PMIC_TPS68470=2*; PMIC_UP6641=3; PMIC_USER0=253; PMIC_USER1=254 | NO |
| Setup | 0x138 | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x139 | w4 | Input Clock | 20 MHz (16) | 20 MHz=16*; 24 MHz=32; 26 MHz=48; 19.2 MHz=64 | NO |
| Setup | 0x13D | w1 | PCH Clock Source | IMGCLKOUT_0 (0) | IMGCLKOUT_0=0*; IMGCLKOUT_1=1; IMGCLKOUT_2=2; IMGCLKOUT_3=3; IMGCLKOUT_4=4 | NO |
| Setup | 0x13E | w1 | Number of GPIO Pins | 2 (0x2) | Min=0; Max=4; Step=1 | NO |
| Setup | 0x13F | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x140 | w2 | I2C Address | 73 (0x49) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x142 | w1 | PMIC Flash Panel | Back (41) | Front=33; Back=41* | NO |
| Setup | 0x143 | w1 | WLED1 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x144 | w1 | WLED1 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0x145 | w1 | WLED2 Flash Max Current | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| Setup | 0x146 | w1 | WLED2 Torch Max Current | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| Setup | 0x147 | w1 | SubPlatformId | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x148 | w1 | WLED1 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x149 | w1 | WLED2 Type | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x14A | w1 | Group Pad Number | 22 (0x16) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x14B | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x14C | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x14D | w1 | Group Pad Number | 11 (0xB) | Min=0; Max=23; Step=1 | NO |
| Setup | 0x14E | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x14F | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x150 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x151 | w1 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x152 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x153 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x154 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x155 | w1 | Function | Reset (0) | Reset=0*; Power_En=11; Clock_En=12; pLED_En=13 | NO |
| Setup | 0x156 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x157 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x158 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x159 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x15A | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x15B | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x15C | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x15D | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |

## Setup → Core Disable

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x20C | w1 | Core 0 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x20D | w1 | Core 1 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x20E | w1 | Core 2 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x20F | w1 | Core 3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x210 | w1 | Core 4 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x211 | w1 | Core 5 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x212 | w1 | Core 6 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x213 | w1 | Core 7 | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → Cpu Thermal Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x79 | w1 | ACPI T-States | Disabled (0) | Disabled=0; Enabled=1 | NO |
| CpuSetup | 0x7A | w1 | Bi-directional PROCHOT# | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x7B | w1 | Disable PROCHOT# Output | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x7C | w1 | Disable VR Thermal Alert | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x7D | w1 | PROCHOT Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x7E | w1 | PROCHOT Response | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x7F | w1 | Tcc Activation Offset | 3 (0x3) | Min=0; Max=63; Step=0 | NO |
| CpuSetup | 0x117 | w4 | Tcc Offset Time Window | Disabled (0) | Disabled=0*; 5 ms=5; 10 ms=10; 55 ms=55; 156 ms=156; 375 ms=375; 500 ms=500; 750 ms=750; 1 sec=1000; 2 sec=2000; 3 sec=3000; 4 sec=4000; 5 sec=5000; 6 sec=6000; 7 sec=7000; 8 sec=8000; 10 sec=10000; 12 sec=12000; 14 sec=14000; 16 sec=16000; 20 sec=20000; 24 sec=24000; 28 sec=28000; 32 sec=32000; 40 sec=40000; 48 sec=48000; 56 sec=56000; 64 sec=64000; 80 sec=80000; 96 sec=96000; 112 sec=112000; 128 sec=128000; 160 sec=160000; 192 sec=192000; 224 sec=224000; 256 sec=256000; 320 sec=320000; 384 sec=384000; 448 sec=448000 | NO |
| CpuSetup | 0x11B | w1 | Tcc Offset Clamp Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x11C | w1 | Tcc Offset Lock Enable | Enabled (1) | Disabled=0*; Enabled=1* | NO |
| CpuSetup | 0x134 | w1 | DTS SMM | Disabled (0) | Disabled=0*; Enabled=1; Critical Temp Reporting (Out Of spec)=2 | NO |

## Setup → Custom P-state Table

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x80 | w1 | Number of P states | 0 (0x0) | Min=0; Max=40; Step=0 | NO |
| CpuSetup | 0x81 | w1 | Max P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x82 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x83 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x84 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x85 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x86 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x87 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x88 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x89 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x8A | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x8B | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x8C | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x8D | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x8E | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x8F | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x90 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x91 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x92 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x93 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x94 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x95 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x96 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x97 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x98 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x99 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x9A | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x9B | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x9C | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x9D | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x9E | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0x9F | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA0 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA1 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA2 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA3 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA4 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA5 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA6 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA7 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA8 | w1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xA9 | w1 | Max P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xAA | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xAB | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xAC | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xAD | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xAE | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xAF | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB0 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB1 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB2 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB3 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB4 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB5 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB6 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB7 | w1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| CpuSetup | 0xB8 | w1 | Min P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |

## Setup → DMI Gen3 ASPM

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x38F | w1 | DMI Gen3 ASPM Control | ASPM L1 (2) | Disabled=0; Auto=4; ASPM L0s=1; ASPM L1=2*; ASPM L0sL1=3 | NO |
| SaSetup | 0x390 | w1 | DMI Gen3 L1 Exit Latency | 4 (0x4) | Min=0; Max=7; Step=1 | NO |

## Setup → DMI/OPI Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x97 | w1 | DMI Max Link Speed | Gen3 (3) | Auto=0; Gen1=1; Gen2=2; Gen3=3* | NO |
| SaSetup | 0x98 | w1 | DMI De-emphasis Control | -3.5 dB (1) | -6 dB=0; -3.5 dB=1* | NO |
| SaSetup | 0x99 | w1 | DMI Gen3 Eq Phase 2 | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x9A | w1 | DMI Gen3 Eq Phase 3 Method | Auto (0) | Auto=0*; Adaptive Hardware Equalization=1; Adaptive Software Equalization=2; Static Equalization=3; Disabled=4 | NO |
| SaSetup | 0x9B | w1 | Program Static Phase1 Eq | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x38E | w1 | DMI Gen3 ASPM | ASPM L1 (2) | Disabled=0; Auto=4; ASPM L0s=1; ASPM L1=2*; ASPM L0sL1=3 | NO |

## Setup → Debug

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| AuditMode | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| CpuSetup | 0xC2 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| CpuSetup | 0xE4 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| CpuSetup | 0x11D | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| CpuSetup | 0x12C | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| CpuSetup | 0x17E | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| CpuSetup | 0x1A0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| DeployedMode | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| FixedBootNum | 0x0 | w2 | (sin nombre) | 4 (0x4) | Min=0; Max=65535; Step=0 |  |
| HideCdromBootOption | 0x0 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 |  |
| HideFanAlwaysOn | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| HideHPALCSataHdd | 0x0 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 |  |
| InternalDisallowTpmFlag | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| MSFTDebugPolicy | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| MeSetup | 0x1 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| MeSetup | 0x2 | w1 | (sin nombre) | 3 (0x3) | Min=0; Max=255; Step=0 | SI |
| MeSetup | 0x10 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| MeSetupStorage | 0x3 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| MeSetupStorage | 0x4 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| MeSetupStorage | 0x7 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| MeSetupStorage | 0x8 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| MeSetupStorage | 0xD | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| MeSetupStorage | 0xE | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| NBGopPlatformData | 0x0 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 |  |
| NBGopPlatformData | 0x1 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| OEMDeviceStatus | 0x2 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| OEMDeviceStatus | 0x3 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| OEMDeviceStatus | 0x5 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| PchSetup | 0x632 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| PchSetup | 0x633 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| PchSetup | 0x655 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| PendingAction | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| PlatformKey | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| PlatformLangCodes | 0x0 | w2 | (sin nombre) | 28261 (0x6E65) | Min=0; Max=65535; Step=0 |  |
| SaSetup | 0x2 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x100 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| SaSetup | 0x117 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x337 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| SaSetup | 0x338 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x339 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x33A | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3EF | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| SaSetup | 0x3F0 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| SaSetup | 0x3F1 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F2 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F3 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F4 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F5 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F6 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F7 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F8 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3F9 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3FA | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3FB | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3FC | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3FD | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3FE | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x3FF | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x400 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x401 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x402 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x403 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x404 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x405 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x406 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x407 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x408 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x409 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x40A | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x40B | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x40C | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x40D | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x40F | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x1 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x2 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x3 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x4 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x5 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x6 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x7 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x8 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SdioDevConfiguration | 0x9 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SecureBoot | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |
| Setup | 0x4 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x7 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x8 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x9 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0xB | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0xD | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x15 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x16 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x17 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x18 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x19 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 | SI |
| Setup | 0x71 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x72 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x5F5 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x61E | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x646 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x701 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x702 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x703 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x704 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x751 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x795 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7A0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x8E9 | w2 | (sin nombre) | 1 (0x1) | Min=0; Max=65535; Step=0 | SI |
| Setup | 0xA21 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0xA2C | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0xA46 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| SetupMode | 0x0 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 |  |
| UefiFixedBootNum | 0x0 | w2 | (sin nombre) | 4 (0x4) | Min=0; Max=65535; Step=0 |  |
| VendorKeys | 0x0 | w1 | (sin nombre) | 1 (0x1) | Min=0; Max=255; Step=0 |  |
| WindowsToGo | 0x0 | w1 | (sin nombre) | 0 (0x0) | Min=0; Max=255; Step=0 |  |

## Setup → Debug Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| DebugConfigData | 0x1 | w1 | Serial Debug Messages | Load, Error, Warnings & Info (3) | Disabled=0; Error Only=1; Error & Warnings=2; Load, Error, Warnings & Info=3; Load, Error, Warnings, Info & Event=4; Load, Error, Warnings, Info & Verbose=5 | NO |
| DebugConfigData | 0x2 | w1 | Serial Debug Message Baud Rate | 115200 (7) | 9600=3; 19200=4; 57600=6; 115200=7* | NO |
| DebugConfigData | 0x3 | w1 | RAM | Disabled (0) | Disabled=0; Enabled=1 | NO |
| DebugConfigData | 0x4 | w1 | Legacy UART | Enabled (1) | Disabled=0; Enabled=1 | NO |
| DebugConfigData | 0x5 | w1 | USB3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| DebugConfigData | 0x6 | w1 | Serial IO UART | Enabled (1) | Disabled=0; Enabled=1 | NO |
| DebugConfigData | 0x7 | w1 | Trace Hub | Enabled (1) | Disabled=0; Enabled=1 | NO |
| DebugConfigData | 0x8 | w1 | Controller Number | Serial IO UART 2 (2) | Serial IO UART 0=0; Serial IO UART 1=1; Serial IO UART 2=2* | NO |
| DebugConfigData | 0x9 | w4 | Baud Rate | 115200 (115200) | 9600=9600; 19200=19200; 57600=57600; 115200=115200*; 460800=460800; 921600=921600; 1500000=1500000; 1843200=1843200; 3000000=3000000; 3686400=3686400; 6000000=6000000 | NO |
| DebugConfigData | 0xD | w1 | Stop Bits | 1 (1) | Default=0; 1=1*; 1.5=2; 2=3 | NO |
| DebugConfigData | 0xE | w1 | Parity Bits | None (1) | Default=0; None=1*; Even=2; Odd=3 | NO |
| DebugConfigData | 0xF | w1 | Flow Control | Disabled (0) | Disabled=0; Enabled=1 | NO |
| DebugConfigData | 0x10 | w1 | Word Length | 8 BITS (8) | 5 BITS=5; 6 BITS=6; 7 BITS=7; 8 BITS=8* | NO |

## Setup → Debug Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x8 | w1 | Kernel Debug Serial Port | Legacy UART (0) | Legacy UART=0; SERIALIO UART2=3 | NO |
| Setup | 0x79C | w1 | Kernel Debug Patch | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SiSetup | 0x1 | w1 | Platform Debug Consent | Disabled (0) | Disabled=0*; Enabled (USB2 DbC)=5; Enabled (DCI OOB)=2; Enabled (2 Wire DCI OOB)=6; Enabled (USB3 DbC)=3; Enabled (XDP/MIPI60)=4; Manual=7 | NO |

## Setup → Demo Board

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA0D | w1 | CRB Test | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → External Gfx Card Primary Display Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA25 | w1 | Primary PEG | Auto (0) | Auto=0*; PEG11=1; PEG12=2 | NO |
| Setup | 0xA26 | w1 | Primary PCIE | Auto (0) | Auto=0*; PCIE1=1; PCIE2=2; PCIE3=3; PCIE4=4; PCIE5=5; PCIE6=6; PCIE7=7; PCIE8=8; PCIE9=9; PCIE10=10; PCIE11=11; PCIE12=12; PCIE13=13; PCIE14=14; PCIE15=15; PCIE16=16; PCIE17=17; PCIE18=18; PCIE19=19 | NO |

## Setup → Extra options 

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x995 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x996 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x997 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x998 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x999 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x99A | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x99B | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x99C | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x99D | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x99E | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x99F | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A0 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A1 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A2 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A3 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A4 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A5 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A6 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A7 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A8 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9A9 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9AA | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9AB | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9AC | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x9AD | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9AF | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9B1 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9B3 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9B5 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9B7 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9B9 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9BB | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9BD | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9BF | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9C1 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9C3 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9C5 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9C7 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9C9 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9CB | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9CD | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9CF | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9D1 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9D3 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9D5 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9D7 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9D9 | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9DB | w2 | Prefetchable Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| Setup | 0x9DD | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9DE | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9DF | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E0 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E1 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E2 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E3 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E4 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E5 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E6 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E7 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E8 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9E9 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9EA | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9EB | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9EC | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9ED | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9EE | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9EF | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F0 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F1 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F2 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F3 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F4 | w1 | Reseved Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F5 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F6 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F7 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F8 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9F9 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9FA | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9FB | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9FC | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9FD | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9FE | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0x9FF | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA00 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA01 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA02 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA03 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA04 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA05 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA06 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA07 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA08 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA09 | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA0A | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA0B | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |
| Setup | 0xA0C | w1 | Prefetchable Memory Alignment | 1 (0x1) | Min=1; Max=31; Step=1 | NO |

## Setup → FIVR Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x68A | w1 | Enable Rail in S0i1/S0i2 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x68B | w1 | Enable Rail in S0i3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x68C | w1 | Enable Rail in S3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x68D | w1 | Enable Rail in S4 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x68E | w1 | Enable Rail in S5 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x68F | w1 | Enable Rail in S0i1/S0i2 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x690 | w1 | Enable Rail in S0i3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x691 | w1 | Enable Rail in S3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x692 | w1 | Enable Rail in S4 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x693 | w1 | Enable Rail in S5 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x696 | w1 | Enable Rail in S3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x697 | w1 | Enable Rail in S4 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x698 | w1 | Enable Rail in S5 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x699 | w1 | Active Switch Supported | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x69A | w1 | Normal Active Voltage Supported | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x69B | w1 | Minimum Active Voltage | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x69C | w1 | Minimum Retention Voltage | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x69D | w1 | Active Switch Supported | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x69E | w1 | Normal Active Voltage Supported | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x69F | w1 | Minimum Active Voltage | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x6A0 | w1 | Minimum Retention Voltage | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x6A2 | w2 | External V1P05 Voltage Value | 420 (0x1A4) | Min=0; Max=4095; Step=1 | NO |
| PchSetup | 0x6A5 | w2 | External Vnn Voltage Value | 420 (0x1A4) | Min=0; Max=4095; Step=1 | NO |
| PchSetup | 0x6A8 | w2 | External Vnn Sx Voltage Value | 420 (0x1A4) | Min=0; Max=4095; Step=1 | NO |
| PchSetup | 0x6AA | w1 | Retention to Low Current Mode | 43 (0x2B) | Min=0; Max=255; Step=1 | NO |
| PchSetup | 0x6AB | w1 | Retention to High Current Mode | 54 (0x36) | Min=0; Max=255; Step=1 | NO |
| PchSetup | 0x6AC | w1 | Low to High Current Mode | 12 (0xC) | Min=0; Max=255; Step=1 | NO |
| PchSetup | 0x6AD | w2 | Off to High Current Mode | 150 (0x96) | Min=0; Max=4095; Step=1 | NO |
| PchSetup | 0x6AF | w1 | FIVR Dynamic PM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x6B9 | w2 | External V1P05 Icc Max Value | 500 (0x1F4) | Min=0; Max=500; Step=1 | NO |
| PchSetup | 0x6BB | w2 | External Vnn Icc Max Value | 500 (0x1F4) | Min=0; Max=500; Step=1 | NO |
| PchSetup | 0x6BD | w2 | External Vnn Sx Icc Max Value | 500 (0x1F4) | Min=0; Max=500; Step=1 | NO |

## Setup → Flash Options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x404 | w1 | Flash Model | PMIC - WRC (1) | External - LM3643=0; PMIC - WRC=1* | NO |
| Setup | 0x405 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x425 | w1 | I2C Channel | I2C1 (1) | I2C0=0; I2C1=1*; I2C2=2; I2C3=3; I2C4=4; I2C5=5 | NO |
| Setup | 0x426 | w2 | I2C Address | 103 (0x67) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x428 | w1 | Group Pad Number | 5 (0x5) | Min=0; Max=88; Step=1 | NO |
| Setup | 0x429 | w2 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x42B | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x42C | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x42D | w1 | Flash Driver Operating Mode | Don't flash or light up (0) | Don't flash or light up=0*; Light with ITORCH current continuously=1; Flash with IFLASH current when TRIGGERed=2 | NO |
| Setup | 0x42E | w1 | Flash Model | PMIC - WRC (1) | External - LM3643=0; PMIC - WRC=1* | NO |
| Setup | 0x42F | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x44F | w1 | I2C Channel | I2C2 (2) | I2C0=0; I2C1=1; I2C2=2*; I2C3=3; I2C4=4; I2C5=5 | NO |
| Setup | 0x450 | w2 | I2C Address | 103 (0x67) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x452 | w1 | Group Pad Number | 3 (0x3) | Min=0; Max=88; Step=1 | NO |
| Setup | 0x453 | w2 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x455 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x456 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x457 | w1 | Flash Driver Operating Mode | Don't flash or light up (0) | Don't flash or light up=0*; Light with ITORCH current continuously=1; Flash with IFLASH current when TRIGGERed=2 | NO |
| Setup | 0x458 | w1 | Flash Model | External - LM3643 (0) | External - LM3643=0*; PMIC - WRC=1 | NO |
| Setup | 0x459 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x479 | w1 | I2C Channel | I2C2 (2) | I2C0=0; I2C1=1; I2C2=2*; I2C3=3; I2C4=4; I2C5=5 | NO |
| Setup | 0x47A | w2 | I2C Address | 99 (0x63) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x47C | w1 | Group Pad Number | 18 (0x12) | Min=0; Max=88; Step=1 | NO |
| Setup | 0x47D | w2 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x47F | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x480 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x481 | w1 | Flash Driver Operating Mode | Don't flash or light up (0) | Don't flash or light up=0*; Light with ITORCH current continuously=1; Flash with IFLASH current when TRIGGERed=2 | NO |
| Setup | 0x482 | w1 | Flash Model | PMIC - WRC (1) | External - LM3643=0; PMIC - WRC=1* | NO |
| Setup | 0x483 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x4A3 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x4A4 | w2 | I2C Address | 103 (0x67) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x4A6 | w1 | Group Pad Number | 3 (0x3) | Min=0; Max=88; Step=1 | NO |
| Setup | 0x4A7 | w2 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x4A9 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x4AA | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x4AB | w1 | Flash Driver Operating Mode | Don't flash or light up (0) | Don't flash or light up=0*; Light with ITORCH current continuously=1; Flash with IFLASH current when TRIGGERed=2 | NO |
| Setup | 0x4AC | w1 | Flash Model | PMIC - WRC (1) | External - LM3643=0; PMIC - WRC=1* | NO |
| Setup | 0x4AD | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x4CD | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x4CE | w2 | I2C Address | 103 (0x67) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x4D0 | w1 | Group Pad Number | 3 (0x3) | Min=0; Max=88; Step=1 | NO |
| Setup | 0x4D1 | w2 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x4D3 | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x4D4 | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x4D5 | w1 | Flash Driver Operating Mode | Don't flash or light up (0) | Don't flash or light up=0*; Light with ITORCH current continuously=1; Flash with IFLASH current when TRIGGERed=2 | NO |
| Setup | 0x4D6 | w1 | Flash Model | PMIC - WRC (1) | External - LM3643=0; PMIC - WRC=1* | NO |
| Setup | 0x4D7 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x4F7 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x4F8 | w2 | I2C Address | 103 (0x67) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x4FA | w1 | Group Pad Number | 3 (0x3) | Min=0; Max=88; Step=1 | NO |
| Setup | 0x4FB | w2 | Group Number | D (8) | A=2; B=0; C=11; D=8*; E=14; F=12; H=7; R=3; S=6; T=1; U=9; A=0; B=2; C=5; D=4*; E=10; F=11; G=7; H=13; R=1; S=6; I=16; J=14 | NO |
| Setup | 0x4FD | w1 | Active Value | 1 (0x1) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x4FE | w1 | Initial Value | 0 (0x0) | Min=0; Max=1; Step=1 | NO |
| Setup | 0x4FF | w1 | Flash Driver Operating Mode | Don't flash or light up (0) | Don't flash or light up=0*; Light with ITORCH current continuously=1; Flash with IFLASH current when TRIGGERed=2 | NO |
| Setup | 0x8ED | w1 | Flash Mode | White Led (1) | Disabled=0; White Led=1*; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x8EE | w1 | Flash Mode | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x8EF | w1 | Flash Mode | IR Led (3) | Disabled=0; White Led=1; Warm Led=2; IR Led=3*; Xeon Led=4 | NO |
| Setup | 0x8F0 | w1 | Flash Mode | IR Led (3) | Disabled=0; White Led=1; Warm Led=2; IR Led=3*; Xeon Led=4 | NO |
| Setup | 0x8F1 | w1 | Flash Mode | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |
| Setup | 0x8F2 | w1 | Flash Mode | Disabled (0) | Disabled=0*; White Led=1; Warm Led=2; IR Led=3; Xeon Led=4 | NO |

## Setup → GT

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x1EC | w1 | GT OverClocking Frequency | 0 (0x0) | Min=0; Max=60; Step=1 | NO |
| SaSetup | 0x1ED | w1 | GT Voltage Mode | Adaptive (0) | Adaptive=0*; Override=1 | NO |
| SaSetup | 0x1EE | w2 | GT Voltage Offset | 50 (0x32) | Min=0; Max=1000; Step=1 | SI |
| SaSetup | 0x1F0 | w1 | Offset Prefix | - (1) | +=0*; -=1 | SI |
| SaSetup | 0x1F1 | w2 | GT Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| SaSetup | 0x1F3 | w2 | GT Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| SaSetup | 0x1F5 | w1 | GT OverClocking Frequency | 0 (0x0) | Min=0; Max=60; Step=1 | NO |
| SaSetup | 0x1F6 | w1 | GT Voltage Mode | Adaptive (0) | Adaptive=0*; Override=1 | NO |
| SaSetup | 0x1F7 | w2 | GTU Voltage Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| SaSetup | 0x1F9 | w1 | Offset Prefix | + (0) | +=0*; -=1 | NO |
| SaSetup | 0x1FA | w2 | GT Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| SaSetup | 0x1FC | w2 | GT Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |

## Setup → GT - Power Management Control

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x36 | w1 | RC6(Render Standby) | Enabled (1) | Disabled=0; Enabled=1 | NO |
| SaSetup | 0x48 | w1 | Maximum GT frequency | Default Max Frequency (255) | Default Max Frequency=255; 100Mhz=2; 150Mhz=3; 200Mhz=4; 250Mhz=5; 300Mhz=6; 350Mhz=7; 400Mhz=8; 450Mhz=9; 500Mhz=10; 550Mhz=11; 600Mhz=12; 650Mhz=13; 700Mhz=14; 750Mhz=15; 800Mhz=16; 850Mhz=17; 900Mhz=18; 950Mhz=19; 1000Mhz=20; 1050Mhz=21; 1100Mhz=22; 1150Mhz=23; 1200Mhz=24 | NO |
| SaSetup | 0x49 | w1 | Disable Turbo GT frequency | Disabled (0) | Enabled=1; Disabled=0* | NO |

## Setup → Gen3 RxCTLE Control

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0xB4 | w1 | Bundle0 | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| SaSetup | 0xB5 | w1 | Bundle1 | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| SaSetup | 0xB6 | w1 | Bundle2 | 0 (0x0) | Min=0; Max=15; Step=1 | NO |
| SaSetup | 0xB7 | w1 | Bundle3 | 0 (0x0) | Min=0; Max=15; Step=1 | NO |

## Setup → Graphics Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x38 | w1 | ALS Support | Disabled (0) | Enabled=2; Disabled=0* | NO |
| SaSetup | 0x3B | w1 | GTT Size | 8MB (3) | 2MB=1; 4MB=2; 8MB=3* | NO |
| SaSetup | 0x3C | w1 | Aperture Size | 256MB (1) | 128MB=0; 256MB=1; 512MB=3; 1024MB=7 | NO |
| SaSetup | 0x3D | w1 | PSMI SUPPORT | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3E | w1 | PSMI Region Size | 32MB (0) | 32MB=0; 288MB=1; 544MB=2; 800MB=3; 1024MB=4 | NO |
| SaSetup | 0x3F | w1 | DiSM Size | 0GB (0) | 0GB=0*; 1GB=1; 2GB=2; 3GB=3; 4GB=4; 5GB=5; 6GB=6; 7GB=7 | NO |
| SaSetup | 0x40 | w1 | VDD Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x41 | w1 | PM Support | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x42 | w1 | Intel Graphics Pei Display Peim | Disabled (0) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x43 | w1 | PAVP Enable | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x44 | w1 | VBT Select | eDP (0) | eDP=0*; MIPI=1 | NO |
| SaSetup | 0x46 | w1 | Cdynmax Clamping Enable | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x47 | w1 | Cd Clock Frequency | Max CdClock freq based on Reference Clk (255) | 192 Mhz=0; 312 Mhz=2; 324 Mhz=3; 552 Mhz=5; 648 Mhz=7; 307.2 Mhz=1; 326.4 Mhz=4; 556.8 Mhz=6; 652.8 Mhz=8; Max CdClock freq based on Reference Clk=255* | NO |
| SaSetup | 0x4A | w1 | Skip Full CD Clock Init | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x4B | w1 | DFD Restore | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x4C | w1 | RC1p Support | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x84 | w1 | DVMT Pre-Allocated | 128M (4) | 0M=0; 32M=1; 64M=2; 96M=3; 128M=4; 160M=5; 4M=240; 8M=241; 12M=242; 16M=243; 20M=244; 24M=245; 28M=246; 32M/F7=247; 36M=248; 40M=249; 44M=250; 48M=251; 52M=252; 56M=253; 60M=254 | SI |
| SaSetup | 0x85 | w1 | DVMT Total Gfx Mem | MAX (3) | 128M=1; 256M=2; MAX=3 | SI |
| SaSetup | 0xBA | w1 | Primary Display | Auto (3) | Auto=3; IGFX=0; PEG Slot=1; PCH PCI=2; HG=4* | SI |
| SaSetup | 0xBB | w1 | Select PCIE Card | Auto (2) | Auto=2*; Elk Creek 4=0; PEG Eval=1 | NO |
| SaSetup | 0xBC | w2 | HG Delay After Power Enable | 11 (0xB) | Min=0; Max=1000; Step=0 | NO |
| SaSetup | 0xBE | w2 | HG Delay After Hold Reset | 3 (0x3) | Min=0; Max=1000; Step=0 | NO |
| SaSetup | 0xC0 | w1 | Internal Graphics | Enabled (1) | Auto=2; Disabled=0; Enabled=1 | SI |
| SaSetup | 0xC1 | w1 | Graphics Turbo IMON Current | 31 (0x1F) | Min=14; Max=31; Step=1 | NO |
| SaSetup | 0x1DD | w1 | Skip Scaning of External Gfx Card | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1E3 | w1 | IUER Button Enable | Disabled (0) | Disabled=0; Enabled=1 | NO |
| SaSetup | 0x387 | w1 | Hg Slot | PEG Slot (1) | PEG Slot=1*; PCH Slot=0 | NO |

## Setup → HD Audio Advanced Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x4D2 | w1 | iDisplay Audio Disconnect | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4D3 | w1 | PME Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4E2 | w1 | HD Audio Link Frequency | 24 MHz (2) | 6 MHz=0; 12 MHz=1; 24 MHz=2* | NO |
| PchSetup | 0x4E3 | w1 | iDisplay Audio Link Frequency | 96 MHz (4) | 48 MHz=3; 96 MHz=4* | NO |
| PchSetup | 0x4E4 | w1 | iDisplay Audio Link T-Mode | 8T Mode (3) | 2T Mode=0; 4T Mode=2; 8T Mode=3*; 16T Mode=4 | NO |
| PchSetup | 0x4E5 | w1 | Codec Sx Wake Capability | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4E6 | w1 | Autonomous Clock Stop SNDW #1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4E7 | w1 | Autonomous Clock Stop SNDW #2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4E8 | w1 | Autonomous Clock Stop SNDW #3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4E9 | w1 | Autonomous Clock Stop SNDW #4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4EA | w1 | Data On Active Interval Select SNDW #1 | 4 clock periods (1) | 3 clock periods=0; 4 clock periods=1*; 5 clock periods=2; 6 clock periods=3 | NO |
| PchSetup | 0x4EB | w1 | Data On Active Interval Select SNDW #2 | 4 clock periods (1) | 3 clock periods=0; 4 clock periods=1*; 5 clock periods=2; 6 clock periods=3 | NO |
| PchSetup | 0x4EC | w1 | Data On Active Interval Select SNDW #3 | 4 clock periods (1) | 3 clock periods=0; 4 clock periods=1*; 5 clock periods=2; 6 clock periods=3 | NO |
| PchSetup | 0x4ED | w1 | Data On Active Interval Select SNDW #4 | 4 clock periods (1) | 3 clock periods=0; 4 clock periods=1*; 5 clock periods=2; 6 clock periods=3 | NO |
| PchSetup | 0x4EE | w1 | Data On Delay Select SNDW #1 | 3 clock periods (1) | 2 clock periods=0; 3 clock periods=1* | NO |
| PchSetup | 0x4EF | w1 | Data On Delay Select SNDW #2 | 3 clock periods (1) | 2 clock periods=0; 3 clock periods=1* | NO |
| PchSetup | 0x4F0 | w1 | Data On Delay Select SNDW #3 | 3 clock periods (1) | 2 clock periods=0; 3 clock periods=1* | NO |
| PchSetup | 0x4F1 | w1 | Data On Delay Select SNDW #4 | 3 clock periods (1) | 2 clock periods=0; 3 clock periods=1* | NO |

## Setup → HD Audio Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x4CF | w1 | HD Audio | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4D0 | w1 | Audio DSP | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4D1 | w1 | Audio DSP Compliance Mode | UAA (HDA Inbox/IntelSST) (1) | Non-UAA (IntelSST)=0; UAA (HDA Inbox/IntelSST)=1* | NO |
| PchSetup | 0x4D5 | w1 | HDA Link | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4D6 | w1 | DMIC #0 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4D7 | w1 | DMIC #1 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4D8 | w1 | SNDW #1 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4D9 | w1 | SNDW #2 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4DA | w1 | SNDW #3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4DB | w1 | SNDW #4 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4DC | w1 | SSP #0 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4DD | w1 | SSP #1 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4DE | w1 | SSP #2 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4DF | w1 | SSP #3 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4E0 | w1 | SSP #4 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4E1 | w1 | SSP #5 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4F2 | w1 | HDA-Link Codec Select | External Kit (1) | Platform Onboard=0; External Kit=1* | NO |
| PchSetup | 0x6C0 | w1 | Dmic Clock Source Select | ClkA (1) | Both=0; ClkA=1*; ClkB=2 | NO |
| PchSetup | 0x6C1 | w1 | Dmic Clock Source Select | ClkA (1) | Both=0; ClkA=1*; ClkB=2 | NO |

## Setup → HD Audio DSP Features Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x4F3 | w1 | I2S Codec Select | Disabled (0) | Disabled=0*; Realtek ALC274=1; Realtek ALC1308=2 | NO |
| PchSetup | 0x4F4 | w1 | DMIC | Disabled (0) | Disabled=0; 1 Mic Array=3; 2 Mic Array=1; 4 Mic Array=2 | NO |
| PchSetup | 0x4F5 | w1 | Bluetooth | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4F6 | w1 | I2S | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4F7 | w1 | NHLT External Table | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x4F8 | w1 | WoV (Wake on Voice) | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4F9 | w1 | Bluetooth Sideband | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4FA | w1 | Codec based VAD | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4FD | w1 | BT Intel HFP | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4FE | w1 | BT Intel A2DP | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x4FF | w1 | DSP based Speech  Pre-Processing Disabled | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x500 | w1 | Voice Activity Detection | Windows 10 Voice Activation (1) | Intel Wake on Voice=0; Windows 10 Voice Activation=1* | NO |
| PchSetup | 0x501 | w1 | Waves Post-process | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x502 | w1 | DTS | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x503 | w1 | IntelSST Speech | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x504 | w1 | Dolby | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x505 | w1 | Waves Pre-process | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x506 | w1 | Audyssey | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x507 | w1 | Maxim Smart AMP | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x508 | w1 | ForteMedia SAMSoft | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x50A | w1 | Sound Research IP | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x50B | w1 | Conexant Pre-Process | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x50C | w1 | Conexant Smart Amp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x50D | w1 | Realtek Post-Process | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x50E | w1 | Realtek Smart Amp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x50F | w1 | Icepower IP MFX sub module | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x510 | w1 | Icepower IP EFX sub module | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x511 | w1 | Icepower IP SFX sub module | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x512 | w1 | Voice Preprocessing | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x51E | w1 | Custom Module 'Alpha' | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x51F | w1 | Custom Module 'Beta' | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x520 | w1 | Custom Module 'Gamma' | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x521 | w72 | 'Alpha' GUID: | — | MinSize=36; MaxSize=36 | NO |
| PchSetup | 0x56B | w72 | 'Beta'  GUID: | — | MinSize=36; MaxSize=36 | NO |
| PchSetup | 0x5B5 | w72 | 'Gamma' GUID: | — | MinSize=36; MaxSize=36 | NO |

## Setup → Hard Drive Utilities

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| ALCSetup | 0x14 | w1 | MBR and GPT saving to Flash | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → ISH Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x609 | w1 | ISH Controller | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x60A | w1 | SPI_0 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x60B | w1 | SPI_0 CS_0 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x60C | w1 | UART0 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x60D | w1 | UART1 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x60E | w1 | I2C0 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x60F | w1 | I2C1 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x610 | w1 | I2C2 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x611 | w1 | GP_0 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x612 | w1 | GP_1 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x613 | w1 | GP_2 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x614 | w1 | GP_3 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x615 | w1 | GP_4 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x616 | w1 | GP_5 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x617 | w1 | GP_6 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x618 | w1 | GP_7 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x619 | w1 | PDT Unlock Message | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → Integrated Thunderbolt(TM) Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x6FE | w1 | Os Native Resource Balance | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x737 | w2 | Force Poweron Timeout value for ITBT | 500 (0x1F4) | Min=1; Max=65535; Step=1 | NO |
| Setup | 0x739 | w2 | Connect Topology Timeout value for ITBT | 5000 (0x1388) | Min=0; Max=65535; Step=1 | NO |
| Setup | 0x79D | w1 | ITBT RTD3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x79E | w2 | ITBT RTD3 EXIT DELAY | 0 (0x0) | Min=0; Max=20000; Step=1 | NO |
| Setup | 0x8F9 | w1 | PCIE Tunneling for USB4 | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Intel(R) Dynamic Tuning Technology Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x5FE | w1 | Intel(R) Dynamic Tuning Technology | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x5FF | w1 | Intel(R) Dynamic Tuning Technology Configuration | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x600 | w1 | Processor Thermal Device | SA Thermal Device (1) | Disabled=0; SA Thermal Device=1* | NO |
| Setup | 0x607 | w4 | PPCC Step Size | 0.5 Watts (500) | 0.5 Watts=500*; 1.0 Watts=1000; 1.5 Watts=1500; 2.0 Watts=2000 | NO |
| Setup | 0x617 | w1 | FAN1 Device | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x618 | w1 | Charger participant | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x619 | w1 | Power participant | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x61A | w2 | Intel(R) Dynamic Tuning Technology Battery Sampling Period | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| Setup | 0x61C | w1 | Battery Participant | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x61D | w1 | INT3400 Device | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x61F | w1 | Sensor Device 1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x620 | w1 | Sensor Device 2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x621 | w1 | Sensor Device 3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x622 | w1 | Sensor Device 4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x623 | w1 | Sensor Device 5 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x624 | w1 | PCH FIVR Participant | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → Intel(R) Ultrabook Event Support

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x1DF | w1 | Slate Mode boot value | Slate Mode (0) | Slate Mode=0*; Laptop Mode=1 | NO |
| SaSetup | 0x1E0 | w1 | Slate Mode on S3 and S4 resume | No change (0) | No change=0*; Toggle=1 | NO |
| SaSetup | 0x1E1 | w1 | Dock Mode boot value | Undocked (0) | Undocked=0*; Docked=1 | NO |
| SaSetup | 0x1E2 | w1 | Dock Mode upon S3 and S4 resume | No change (0) | No change=0*; Toggle=1 | NO |
| SaSetup | 0x1E4 | w1 | IUER Slate Enable | Enabled (1) | Disabled=0; Enabled=1 | NO |
| SaSetup | 0x1E5 | w1 | IUER Dock Enable | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → Key Management

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SecureBootSetup | 0x2 | w1 | Factory Key Provision | Disabled (0) | Disabled=0; Enabled=1* | NO |

## Setup → LCD Control

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x32 | w1 | Primary IGFX Boot Display | VBIOS Default (0) | VBIOS Default=0*; EFP=4; LFP=8; EFP3=32; EFP2=64; EFP4=16 | NO |
| SaSetup | 0x33 | w1 | Secondary IGFX Boot Display | Disabled (0) | Disabled=0*; EFP=4; EFP3=32; EFP2=64; EFP4=16 | NO |
| SaSetup | 0x34 | w1 | LCD Panel Type | VBIOS Default (0) | VBIOS Default=0*; 640x480    LVDS=1; 800x600    LVDS=2; 1024x768   LVDS=3; 1280x1024  LVDS=4; 1400x1050  LVDS1=5; 1400x1050  LVDS2=6; 1600x1200  LVDS=7; 1280x768   LVDS=8; 1680x1050  LVDS=9; 1920x1200  LVDS=10; 1600x900   LVDS=13; 1280x800   LVDS=14; 1280x600   LVDS=15; 2048x1536  LVDS=16; 1366x768  LVDS=17 | NO |
| SaSetup | 0x35 | w1 | Panel Scaling | Auto (0) | Auto=0*; Off=1; Force Scaling=6 | NO |
| SaSetup | 0x37 | w1 | Backlight Control | PWM Normal (2) | PWM Inverted=0; PWM Normal=2* | NO |
| SaSetup | 0x39 | w1 | Active LFP | eDP Port-A (3) | No eDP=0; eDP Port-A=3* | NO |
| SaSetup | 0x3A | w1 | Panel Color Depth | 18 Bit (0) | 18 Bit=0*; 24 Bit=1 | NO |
| SaSetup | 0x45 | w1 | Backlight Brightness | 255 (0xFF) | Min=0; Max=255; Step=0 | NO |

## Setup → Link0 options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x15E | w1 | Sensor Model | IMX362 (15) | IMX135=0; OV5693=1; IMX179=2; OV8858=3; OV2740-IVCAM=4; OV9728=5; IMX188=6; IMX208=7; OV5670=8; OV8865=9; HM2051=10; OV2742=11; OV9234=12; OV8856=13; OV16860=14; IMX362=15*; IMX488=16; OVTI01AS=17; OV13858=18; OVTI5678=19; OVTI9738=20; HIMAX11B1=21; User Custom=255 | NO |
| Setup | 0x15F | w16 | Custom HID | — | MinSize=6; MaxSize=8 | NO |
| Setup | 0x171 | w1 | Camera position | Back (105) | Front=97; Back=105* | NO |
| Setup | 0x172 | w30 | Camera module name | A12N08B | MinSize=1; MaxSize=15 | NO |
| Setup | 0x192 | w1 | Number of I2C Components | 2 (0x2) | Min=0; Max=12; Step=1 | NO |
| Setup | 0x193 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x194 | w2 | I2C Address | 26 (0x1A) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x196 | w2 | I2C Address | 12 (0xC) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x198 | w2 | I2C Address | 80 (0x50) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x19A | w2 | I2C Address | 81 (0x51) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x19C | w2 | I2C Address | 82 (0x52) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x19E | w2 | I2C Address | 83 (0x53) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1A0 | w2 | I2C Address | 84 (0x54) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1A2 | w2 | I2C Address | 85 (0x55) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1A4 | w2 | I2C Address | 86 (0x56) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1A6 | w2 | I2C Address | 87 (0x57) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1A8 | w2 | I2C Address | 88 (0x58) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1AA | w2 | I2C Address | 89 (0x59) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x1AC | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1AD | w1 | Device Type | VCM (1) | Sensor=0; VCM=1*; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1AE | w1 | Device Type | EEPROM (2) | Sensor=0; VCM=1; EEPROM=2*; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1AF | w1 | Device Type | EEPROM_EXT1 (3) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3*; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B0 | w1 | Device Type | EEPROM_EXT2 (4) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4*; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B1 | w1 | Device Type | EEPROM_EXT3 (5) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5*; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B2 | w1 | Device Type | EEPROM_EXT4 (6) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6*; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B3 | w1 | Device Type | EEPROM_EXT5 (7) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7*; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B4 | w1 | Device Type | EEPROM_EXT6 (8) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8*; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B5 | w1 | Device Type | EEPROM_EXT7 (9) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9*; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B6 | w1 | Device Type | IO Expander (10) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10*; Flash=12 | NO |
| Setup | 0x1B7 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x1B9 | w1 | CRD Version | CRD-G2 (80) | PTC=16; CRD-D=32; CRD-G=48; Kilshon-PPV=64; CRD-G2=80* | NO |
| Setup | 0x1BA | w1 | MIPI port | 1 (0x1) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x1BB | w1 | LaneUsed | x4 (4) | x1=1; x2=2; x3=3; x4=4*; x8=8 | NO |
| Setup | 0x1BC | w1 | EEPROM Type | ROM_NONE (0) | ROM_NONE=0*; ROM_OTP=1; ROM_EEPROM_16K_64=2; ROM_EEPROM_16K_16=3; ROM_OTP_ACPI_ACPI=4; ROM_ACPI=5; ROM_EEPROM_BRCA016GWZ=6; ROM_EEPROM_24AA32=7; ROM_EEPROM_CAT24C08=8; ROM_EEPROM_M24C64=9; ROM_EEPROM_DW9806B=10; ROM_EEPROM_CAT24C16=16; ROM_EEPROM_CAT24C64=17; ROM_EEPROM_24AA16=18 | NO |
| Setup | 0x1BD | w1 | VCM Type | VCM_AK7371 (15) | VCM_NONE=0; VCM_AD5823=1; VCM_DW9714=2; VCM_AD5816=3; VCM_DW9719=4; VCM_DW9718=5; VCM_DW9806B=6; VCM_WV517S=7; VCM_LC898122XA=8; VCM_LC898212AXB=9; VCM_RESERVED1=10; VCM_RESERVED2=11; VCM_AK7371=15*; VCM_BU64297GWZ=16 | NO |
| Setup | 0x1C2 | w4 | MCLK | 19200000 (0x124F800) | Min=6000000; Max=27000000; Step=100000 | NO |
| Setup | 0x1C6 | w1 | GPIO control | Control Logic 1 (0) | No Control Logic=255; Control Logic 1=0; Control Logic 2=1; Control Logic 3=2; Control Logic 4=3; Control Logic 5=3; Control Logic 6=3 | NO |
| Setup | 0x1C7 | w1 | Flash Support | Enabled (3) | Driver default=0; Disabled=2; Enabled=3* | NO |
| Setup | 0x1C8 | w1 | Privacy LED | Driver default (0) | Driver default=0*; ILEDA, 16mA=1; ILEDB, 2mA=2; ILEDB, 4mA=3; ILEDB, 8mA=4; ILEDB, 16mA=5 | NO |
| Setup | 0x1C9 | w1 | Rotation | 0 (0) | 0=0*; 90=2; 180=4; 270=6 | NO |
| Setup | 0x1CA | w1 | PMIC Position | Position 1 (0) | Position 1=0*; Position 2=1 | NO |
| Setup | 0x1CB | w1 | Voltage Rail | 3 voltage rail (0) | 3 voltage rail=0*; 2 voltage rail=1 | NO |
| Setup | 0x1CC | w1 | PPR Value | 16 (0x10) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x1CD | w1 | PPR Unit | 10 (0xA) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x1CE | w1 | Flash Driver Selection | Disabled (0) | Disabled=0*; External=1; Internal PMIC=2 | NO |
| Setup | 0x8FC | w1 | PortSpeed | 2 (2) | 0=0; 1=1; 2=2*; 3=3; 4=4; 5=5; 6=6 | NO |
| Setup | 0x957 | w1 | Lanes Clock division | 4 4 2 2 (0) | 4 4 2 2=0*; 4 4 3 1=2; 4 4 4 0=3; 8 0 2 2=4; 8 0 3 1=6; 8 0 4 0=7 | NO |

## Setup → Link1 options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x1CF | w1 | Sensor Model | IMX488 (16) | IMX135=0; OV5693=1; IMX179=2; OV8858=3; OV2740-IVCAM=4; OV9728=5; IMX188=6; IMX208=7; OV5670=8; OV8865=9; HM2051=10; OV2742=11; OV9234=12; OV8856=13; OV16860=14; IMX362=15; IMX488=16*; OVTI01AS=17; OV13858=18; OVTI5678=19; OVTI9738=20; HIMAX11B1=21; User Custom=255 | NO |
| Setup | 0x1D0 | w16 | Custom HID | — | MinSize=6; MaxSize=8 | NO |
| Setup | 0x1E2 | w1 | Camera position | Front (97) | Front=97*; Back=105 | NO |
| Setup | 0x1E3 | w30 | Camera module name | 56B6 | MinSize=1; MaxSize=15 | NO |
| Setup | 0x203 | w1 | Number of I2C Components | 1 (0x1) | Min=0; Max=12; Step=1 | NO |
| Setup | 0x204 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x205 | w2 | I2C Address | 55 (0x37) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x207 | w2 | I2C Address | 12 (0xC) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x209 | w2 | I2C Address | 80 (0x50) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x20B | w2 | I2C Address | 81 (0x51) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x20D | w2 | I2C Address | 82 (0x52) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x20F | w2 | I2C Address | 83 (0x53) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x211 | w2 | I2C Address | 84 (0x54) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x213 | w2 | I2C Address | 85 (0x55) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x215 | w2 | I2C Address | 86 (0x56) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x217 | w2 | I2C Address | 87 (0x57) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x219 | w2 | I2C Address | 88 (0x58) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x21B | w2 | I2C Address | 89 (0x59) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x21D | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x21E | w1 | Device Type | VCM (1) | Sensor=0; VCM=1*; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x21F | w1 | Device Type | EEPROM (2) | Sensor=0; VCM=1; EEPROM=2*; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x220 | w1 | Device Type | EEPROM_EXT1 (3) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3*; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x221 | w1 | Device Type | EEPROM_EXT2 (4) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4*; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x222 | w1 | Device Type | EEPROM_EXT3 (5) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5*; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x223 | w1 | Device Type | EEPROM_EXT4 (6) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6*; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x224 | w1 | Device Type | EEPROM_EXT5 (7) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7*; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x225 | w1 | Device Type | EEPROM_EXT6 (8) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8*; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x226 | w1 | Device Type | EEPROM_EXT7 (9) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9*; IO Expander=10; Flash=12 | NO |
| Setup | 0x227 | w1 | Device Type | IO Expander (10) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10*; Flash=12 | NO |
| Setup | 0x228 | w1 | Device Type | Flash (12) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12* | NO |
| Setup | 0x22A | w1 | MIPI port | 5 (0x5) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x22B | w1 | CRD Version | CRD-G2 (80) | PTC=16; CRD-D=32; CRD-G=48; Kilshon-PPV=64; CRD-G2=80* | NO |
| Setup | 0x22C | w1 | LaneUsed | x1 (1) | x1=1*; x2=2; x3=3; x4=4 | NO |
| Setup | 0x22D | w1 | EEPROM Type | ROM_NONE (0) | ROM_NONE=0*; ROM_OTP=1; ROM_EEPROM_16K_64=2; ROM_EEPROM_16K_16=3; ROM_OTP_ACPI_ACPI=4; ROM_ACPI=5; ROM_EEPROM_BRCA016GWZ=6; ROM_EEPROM_24AA32=7; ROM_EEPROM_CAT24C08=8; ROM_EEPROM_M24C64=9; ROM_EEPROM_DW9806B=10; ROM_EEPROM_CAT24C16=16; ROM_EEPROM_CAT24C64=17; ROM_EEPROM_24AA16=18 | NO |
| Setup | 0x22E | w1 | VCM Type | VCM_NONE (0) | VCM_NONE=0*; VCM_AD5823=1; VCM_DW9714=2; VCM_AD5816=3; VCM_DW9719=4; VCM_DW9718=5; VCM_DW9806B=6; VCM_WV517S=7; VCM_LC898122XA=8; VCM_LC898212AXB=9; VCM_RESERVED1=10; VCM_RESERVED2=11; VCM_AK7371=15; VCM_BU64297GWZ=16 | NO |
| Setup | 0x233 | w4 | MCLK | 19200000 (0x124F800) | Min=6000000; Max=27000000; Step=100000 | NO |
| Setup | 0x237 | w1 | GPIO control | Control Logic 1 (0) | No Control Logic=255; Control Logic 1=0*; Control Logic 2=1; Control Logic 3=2; Control Logic 4=3; Control Logic 5=3; Control Logic 6=3 | NO |
| Setup | 0x238 | w1 | Flash Support | Enabled (3) | Driver default=0; Disabled=2; Enabled=3* | NO |
| Setup | 0x239 | w1 | Privacy LED | Driver default (0) | Driver default=0*; ILEDA, 16mA=1; ILEDB, 2mA=2; ILEDB, 4mA=3; ILEDB, 8mA=4; ILEDB, 16mA=5 | NO |
| Setup | 0x23A | w1 | Rotation | 0 (0) | 0=0*; 90=2; 180=4; 270=6 | NO |
| Setup | 0x23B | w1 | PMIC Position | Position 2 (1) | Position 1=0; Position 2=1* | NO |
| Setup | 0x23C | w1 | Voltage Rail | 3 voltage rail (0) | 3 voltage rail=0*; 2 voltage rail=1 | NO |
| Setup | 0x23D | w1 | PPR Value | 16 (0x10) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x23E | w1 | PPR Unit | 10 (0xA) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x23F | w1 | Flash Driver Selection | Disabled (0) | Disabled=0*; External=1; Internal PMIC=2 | NO |
| Setup | 0x8FD | w1 | PortSpeed | 1 (1) | 0=0; 1=1*; 2=2; 3=3; 4=4; 5=5; 6=6 | NO |
| Setup | 0x958 | w1 | Lanes Clock division | 4 4 2 2 (0) | 4 4 2 2=0*; 4 4 3 1=2; 4 4 4 0=3; 8 0 2 2=4; 8 0 3 1=6; 8 0 4 0=7 | NO |

## Setup → Link2 options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x240 | w1 | Sensor Model | IMX362 (15) | IMX135=0; OV5693=1; IMX179=2; OV8858=3; OV2740-IVCAM=4; OV9728=5; IMX188=6; IMX208=7; OV5670=8; OV8865=9; HM2051=10; OV2742=11; OV9234=12; OV8856=13; OV16860=14; IMX362=15*; IMX488=16; OVTI01AS=17; OV13858=18; OVTI5678=19; OVTI9738=20; HIMAX11B1=21; User Custom=255 | NO |
| Setup | 0x241 | w16 | Custom HID | — | MinSize=6; MaxSize=8 | NO |
| Setup | 0x253 | w1 | Camera position | Front (97) | Front=97*; Back=105 | NO |
| Setup | 0x254 | w30 | Camera module name | A12N08BU | MinSize=1; MaxSize=15 | NO |
| Setup | 0x274 | w1 | Number of I2C Components | 1 (0x1) | Min=0; Max=12; Step=1 | NO |
| Setup | 0x275 | w1 | I2C Channel | I2C2 (2) | I2C0=0; I2C1=1; I2C2=2*; I2C3=3; I2C4=4; I2C5=5 | NO |
| Setup | 0x276 | w2 | I2C Address | 26 (0x1A) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x278 | w2 | I2C Address | 14 (0xE) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x27A | w2 | I2C Address | 80 (0x50) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x27C | w2 | I2C Address | 81 (0x51) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x27E | w2 | I2C Address | 82 (0x52) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x280 | w2 | I2C Address | 83 (0x53) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x282 | w2 | I2C Address | 84 (0x54) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x284 | w2 | I2C Address | 85 (0x55) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x286 | w2 | I2C Address | 86 (0x56) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x288 | w2 | I2C Address | 87 (0x57) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x28A | w2 | I2C Address | 88 (0x58) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x28C | w2 | I2C Address | 89 (0x59) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x28E | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x28F | w1 | Device Type | VCM (1) | Sensor=0; VCM=1*; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x290 | w1 | Device Type | EEPROM (2) | Sensor=0; VCM=1; EEPROM=2*; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x291 | w1 | Device Type | EEPROM_EXT1 (3) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3*; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x292 | w1 | Device Type | EEPROM_EXT2 (4) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4*; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x293 | w1 | Device Type | EEPROM_EXT3 (5) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5*; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x294 | w1 | Device Type | EEPROM_EXT4 (6) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6*; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x295 | w1 | Device Type | EEPROM_EXT5 (7) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7*; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x296 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x297 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x298 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x299 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x29B | w1 | CRD Version | CRD-D (32) | PTC=16; CRD-D=32*; CRD-G=48; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x29C | w1 | MIPI port | 4 (0x4) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x29D | w1 | LaneUsed | x2 (2) | x1=1; x2=2*; x3=3; x4=4 | NO |
| Setup | 0x29E | w1 | EEPROM Type | ROM_NONE (0) | ROM_NONE=0*; ROM_OTP=1; ROM_EEPROM_16K_64=2; ROM_EEPROM_16K_16=3; ROM_OTP_ACPI_ACPI=4; ROM_ACPI=5; ROM_EEPROM_BRCA016GWZ=6; ROM_EEPROM_24AA32=7; ROM_EEPROM_CAT24C08=8; ROM_EEPROM_M24C64=9; ROM_EEPROM_DW9806B=10; ROM_EEPROM_CAT24C16=16; ROM_EEPROM_CAT24C64=17; ROM_EEPROM_24AA16=18 | NO |
| Setup | 0x29F | w1 | VCM Type | VCM_NONE (0) | VCM_NONE=0*; VCM_AD5823=1; VCM_DW9714=2; VCM_AD5816=3; VCM_DW9719=4; VCM_DW9718=5; VCM_DW9806B=6; VCM_WV517S=7; VCM_LC898122XA=8; VCM_LC898212AXB=9; VCM_RESERVED1=10; VCM_RESERVED2=11; VCM_AK7371=15; VCM_BU64297GWZ=16 | NO |
| Setup | 0x2A4 | w4 | MCLK | 19200000 (0x124F800) | Min=6000000; Max=27000000; Step=100000 | NO |
| Setup | 0x2A8 | w1 | GPIO control | Control Logic 2 (1) | No Control Logic=255; Control Logic 1=0; Control Logic 2=1*; Control Logic 3=2; Control Logic 4=3; Control Logic 5=3; Control Logic 6=3 | NO |
| Setup | 0x2A9 | w1 | Flash Support | Disabled (2) | Driver default=0; Disabled=2*; Enabled=3 | NO |
| Setup | 0x2AA | w1 | Privacy LED | Driver default (0) | Driver default=0*; ILEDA, 16mA=1; ILEDB, 2mA=2; ILEDB, 4mA=3; ILEDB, 8mA=4; ILEDB, 16mA=5 | NO |
| Setup | 0x2AB | w1 | Rotation | 0 (0) | 0=0*; 90=2; 180=4; 270=6 | NO |
| Setup | 0x2AC | w1 | PMIC Position | Position 1 (0) | Position 1=0*; Position 2=1 | NO |
| Setup | 0x2AD | w1 | Voltage Rail | 3 voltage rail (0) | 3 voltage rail=0*; 2 voltage rail=1 | NO |
| Setup | 0x2AE | w1 | PPR Value | 16 (0x10) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x2AF | w1 | PPR Unit | 10 (0xA) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x2B0 | w1 | Flash Driver Selection | Disabled (0) | Disabled=0; External=1; Internal PMIC=2 | NO |
| Setup | 0x8FE | w1 | PortSpeed | 3 (3) | 0=0; 1=1; 2=2; 3=3*; 4=4; 5=5; 6=6 | NO |
| Setup | 0x959 | w1 | Lanes Clock division | 4 4 2 2 (0) | 4 4 2 2=0*; 4 4 3 1=2; 4 4 4 0=3; 8 0 2 2=4; 8 0 3 1=6; 8 0 4 0=7 | NO |

## Setup → Link3 options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x2B1 | w1 | Sensor Model | OV5693 (1) | IMX135=0; OV5693=1*; IMX179=2; OV8858=3; OV2740-IVCAM=4; OV9728=5; IMX188=6; IMX208=7; OV5670=8; OV8865=9; HM2051=10; OV2742=11; OV9234=12; OV8856=13; OV16860=14; IMX362=15; IMX488=16; OVTI01AS=17; OV13858=18; OVTI5678=19; OVTI9738=20; HIMAX11B1=21; User Custom=255 | NO |
| Setup | 0x2B2 | w16 | Custom HID | — | MinSize=6; MaxSize=8 | NO |
| Setup | 0x2C4 | w1 | Camera position | Back (105) | Front=97; Back=105* | NO |
| Setup | 0x2C5 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x2E5 | w1 | Number of I2C Components | 6 (0x6) | Min=0; Max=12; Step=1 | NO |
| Setup | 0x2E6 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x2E7 | w2 | I2C Address | 16 (0x10) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2E9 | w2 | I2C Address | 12 (0xC) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2EB | w2 | I2C Address | 80 (0x50) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2ED | w2 | I2C Address | 81 (0x51) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2EF | w2 | I2C Address | 82 (0x52) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2F1 | w2 | I2C Address | 83 (0x53) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2F3 | w2 | I2C Address | 84 (0x54) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2F5 | w2 | I2C Address | 85 (0x55) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2F7 | w2 | I2C Address | 86 (0x56) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2F9 | w2 | I2C Address | 87 (0x57) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2FB | w2 | I2C Address | 88 (0x58) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2FD | w2 | I2C Address | 89 (0x59) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x2FF | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x300 | w1 | Device Type | VCM (1) | Sensor=0; VCM=1*; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x301 | w1 | Device Type | EEPROM (2) | Sensor=0; VCM=1; EEPROM=2*; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x302 | w1 | Device Type | EEPROM_EXT1 (3) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3*; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x303 | w1 | Device Type | EEPROM_EXT2 (4) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4*; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x304 | w1 | Device Type | EEPROM_EXT3 (5) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5*; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x305 | w1 | Device Type | EEPROM_EXT4 (6) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6*; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x306 | w1 | Device Type | EEPROM_EXT5 (7) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7*; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x307 | w1 | Device Type | EEPROM_EXT6 (8) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8*; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x308 | w1 | Device Type | EEPROM_EXT7 (9) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9*; IO Expander=10; Flash=12 | NO |
| Setup | 0x309 | w1 | Device Type | IO Expander (10) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10*; Flash=12 | NO |
| Setup | 0x30A | w1 | Device Type | Flash (12) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12* | NO |
| Setup | 0x30C | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x30D | w1 | MIPI port | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x30E | w1 | LaneUsed | x4 (4) | x1=1; x2=2; x3=3; x4=4* | NO |
| Setup | 0x30F | w1 | EEPROM Type | ROM_NONE (0) | ROM_NONE=0*; ROM_OTP=1; ROM_EEPROM_16K_64=2; ROM_EEPROM_16K_16=3; ROM_OTP_ACPI_ACPI=4; ROM_ACPI=5; ROM_EEPROM_BRCA016GWZ=6; ROM_EEPROM_24AA32=7; ROM_EEPROM_CAT24C08=8; ROM_EEPROM_M24C64=9; ROM_EEPROM_DW9806B=10; ROM_EEPROM_CAT24C16=16; ROM_EEPROM_CAT24C64=17; ROM_EEPROM_24AA16=18 | NO |
| Setup | 0x310 | w1 | VCM Type | VCM_NONE (0) | VCM_NONE=0*; VCM_AD5823=1; VCM_DW9714=2; VCM_AD5816=3; VCM_DW9719=4; VCM_DW9718=5; VCM_DW9806B=6; VCM_WV517S=7; VCM_LC898122XA=8; VCM_LC898212AXB=9; VCM_RESERVED1=10; VCM_RESERVED2=11; VCM_AK7371=15; VCM_BU64297GWZ=16 | NO |
| Setup | 0x315 | w4 | MCLK | 19200000 (0x124F800) | Min=6000000; Max=27000000; Step=100000 | NO |
| Setup | 0x319 | w1 | GPIO control | No Control Logic (255) | No Control Logic=255*; Control Logic 1=0; Control Logic 2=1; Control Logic 3=2; Control Logic 4=3; Control Logic 5=3; Control Logic 6=3 | NO |
| Setup | 0x31A | w1 | Flash Support | Driver default (0) | Driver default=0*; Disabled=2; Enabled=3 | NO |
| Setup | 0x31B | w1 | Privacy LED | Driver default (0) | Driver default=0*; ILEDA, 16mA=1; ILEDB, 2mA=2; ILEDB, 4mA=3; ILEDB, 8mA=4; ILEDB, 16mA=5 | NO |
| Setup | 0x31C | w1 | Rotation | 0 (0) | 0=0*; 90=2; 180=4; 270=6 | NO |
| Setup | 0x31D | w1 | PMIC Position | Position 1 (0) | Position 1=0*; Position 2=1 | NO |
| Setup | 0x31E | w1 | Voltage Rail | 3 voltage rail (0) | 3 voltage rail=0*; 2 voltage rail=1 | NO |
| Setup | 0x31F | w1 | PPR Value | 16 (0x10) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x320 | w1 | PPR Unit | 10 (0xA) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x321 | w1 | Flash Driver Selection | Disabled (0) | Disabled=0*; External=1; Internal PMIC=2 | NO |
| Setup | 0x8FF | w1 | PortSpeed | 0 (0) | 0=0*; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6 | NO |
| Setup | 0x95A | w1 | Lanes Clock division | 4 4 2 2 (0) | 4 4 2 2=0*; 4 4 3 1=2; 4 4 4 0=3; 8 0 2 2=4; 8 0 3 1=6; 8 0 4 0=7 | NO |

## Setup → Link4 options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x322 | w1 | Sensor Model | OV5693 (1) | IMX135=0; OV5693=1*; IMX179=2; OV8858=3; OV2740-IVCAM=4; OV9728=5; IMX188=6; IMX208=7; OV5670=8; OV8865=9; HM2051=10; OV2742=11; OV9234=12; OV8856=13; OV16860=14; IMX362=15; IMX488=16; OVTI01AS=17; OV13858=18; OVTI5678=19; OVTI9738=20; HIMAX11B1=21; User Custom=255 | NO |
| Setup | 0x323 | w16 | Custom HID | — | MinSize=6; MaxSize=8 | NO |
| Setup | 0x335 | w1 | Camera position | Back (105) | Front=97; Back=105* | NO |
| Setup | 0x336 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x356 | w1 | Number of I2C Components | 6 (0x6) | Min=0; Max=12; Step=1 | NO |
| Setup | 0x357 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x358 | w2 | I2C Address | 16 (0x10) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x35A | w2 | I2C Address | 12 (0xC) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x35C | w2 | I2C Address | 80 (0x50) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x35E | w2 | I2C Address | 81 (0x51) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x360 | w2 | I2C Address | 82 (0x52) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x362 | w2 | I2C Address | 83 (0x53) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x364 | w2 | I2C Address | 84 (0x54) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x366 | w2 | I2C Address | 85 (0x55) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x368 | w2 | I2C Address | 86 (0x56) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x36A | w2 | I2C Address | 87 (0x57) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x36C | w2 | I2C Address | 88 (0x58) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x36E | w2 | I2C Address | 89 (0x59) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x370 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x371 | w1 | Device Type | VCM (1) | Sensor=0; VCM=1*; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x372 | w1 | Device Type | EEPROM (2) | Sensor=0; VCM=1; EEPROM=2*; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x373 | w1 | Device Type | EEPROM_EXT1 (3) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3*; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x374 | w1 | Device Type | EEPROM_EXT2 (4) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4*; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x375 | w1 | Device Type | EEPROM_EXT3 (5) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5*; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x376 | w1 | Device Type | EEPROM_EXT4 (6) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6*; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x377 | w1 | Device Type | EEPROM_EXT5 (7) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7*; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x378 | w1 | Device Type | EEPROM_EXT6 (8) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8*; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x379 | w1 | Device Type | EEPROM_EXT7 (9) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9*; IO Expander=10; Flash=12 | NO |
| Setup | 0x37A | w1 | Device Type | IO Expander (10) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10*; Flash=12 | NO |
| Setup | 0x37B | w1 | Device Type | Flash (12) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12* | NO |
| Setup | 0x37D | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x37E | w1 | MIPI port | 2 (0x2) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x37F | w1 | LaneUsed | x4 (4) | x1=1; x2=2; x3=3; x4=4* | NO |
| Setup | 0x380 | w1 | EEPROM Type | ROM_NONE (0) | ROM_NONE=0*; ROM_OTP=1; ROM_EEPROM_16K_64=2; ROM_EEPROM_16K_16=3; ROM_OTP_ACPI_ACPI=4; ROM_ACPI=5; ROM_EEPROM_BRCA016GWZ=6; ROM_EEPROM_24AA32=7; ROM_EEPROM_CAT24C08=8; ROM_EEPROM_M24C64=9; ROM_EEPROM_DW9806B=10; ROM_EEPROM_CAT24C16=16; ROM_EEPROM_CAT24C64=17; ROM_EEPROM_24AA16=18 | NO |
| Setup | 0x381 | w1 | VCM Type | VCM_NONE (0) | VCM_NONE=0*; VCM_AD5823=1; VCM_DW9714=2; VCM_AD5816=3; VCM_DW9719=4; VCM_DW9718=5; VCM_DW9806B=6; VCM_WV517S=7; VCM_LC898122XA=8; VCM_LC898212AXB=9; VCM_RESERVED1=10; VCM_RESERVED2=11; VCM_AK7371=15; VCM_BU64297GWZ=16 | NO |
| Setup | 0x386 | w4 | MCLK | 19200000 (0x124F800) | Min=6000000; Max=27000000; Step=100000 | NO |
| Setup | 0x38A | w1 | GPIO control | No Control Logic (255) | No Control Logic=255*; Control Logic 1=0; Control Logic 2=1; Control Logic 3=2; Control Logic 4=3; Control Logic 5=3; Control Logic 6=3 | NO |
| Setup | 0x38B | w1 | Flash Support | Driver default (0) | Driver default=0*; Disabled=2; Enabled=3 | NO |
| Setup | 0x38C | w1 | Privacy LED | Driver default (0) | Driver default=0*; ILEDA, 16mA=1; ILEDB, 2mA=2; ILEDB, 4mA=3; ILEDB, 8mA=4; ILEDB, 16mA=5 | NO |
| Setup | 0x38D | w1 | Rotation | 0 (0) | 0=0*; 90=2; 180=4; 270=6 | NO |
| Setup | 0x38E | w1 | PMIC Position | Position 1 (0) | Position 1=0*; Position 2=1 | NO |
| Setup | 0x38F | w1 | Voltage Rail | 3 voltage rail (0) | 3 voltage rail=0*; 2 voltage rail=1 | NO |
| Setup | 0x390 | w1 | PPR Value | 16 (0x10) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x391 | w1 | PPR Unit | 10 (0xA) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x392 | w1 | Flash Driver Selection | Disabled (0) | Disabled=0*; External=1; Internal PMIC=2 | NO |
| Setup | 0x900 | w1 | PortSpeed | 0 (0) | 0=0*; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6 | NO |
| Setup | 0x95B | w1 | Lanes Clock division | 4 4 2 2 (0) | 4 4 2 2=0*; 4 4 3 1=2; 4 4 4 0=3; 8 0 2 2=4; 8 0 3 1=6; 8 0 4 0=7 | NO |

## Setup → Link5 options

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x393 | w1 | Sensor Model | OV5693 (1) | IMX135=0; OV5693=1*; IMX179=2; OV8858=3; OV2740-IVCAM=4; OV9728=5; IMX188=6; IMX208=7; OV5670=8; OV8865=9; HM2051=10; OV2742=11; OV9234=12; OV8856=13; OV16860=14; IMX362=15; IMX488=16; OVTI01AS=17; OV13858=18; OVTI5678=19; OVTI9738=20; HIMAX11B1=21; User Custom=255 | NO |
| Setup | 0x394 | w16 | Custom HID | — | MinSize=6; MaxSize=8 | NO |
| Setup | 0x3A6 | w1 | Camera position | Back (105) | Front=97; Back=105* | NO |
| Setup | 0x3A7 | w30 | Camera module name | — | MinSize=1; MaxSize=15 | NO |
| Setup | 0x3C7 | w1 | Number of I2C Components | 6 (0x6) | Min=0; Max=12; Step=1 | NO |
| Setup | 0x3C8 | w1 | I2C Channel | I2C3 (3) | I2C0=0; I2C1=1; I2C2=2; I2C3=3*; I2C4=4; I2C5=5 | NO |
| Setup | 0x3C9 | w2 | I2C Address | 16 (0x10) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3CB | w2 | I2C Address | 12 (0xC) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3CD | w2 | I2C Address | 80 (0x50) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3CF | w2 | I2C Address | 81 (0x51) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3D1 | w2 | I2C Address | 82 (0x52) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3D3 | w2 | I2C Address | 83 (0x53) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3D5 | w2 | I2C Address | 84 (0x54) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3D7 | w2 | I2C Address | 85 (0x55) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3D9 | w2 | I2C Address | 86 (0x56) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3DB | w2 | I2C Address | 87 (0x57) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3DD | w2 | I2C Address | 88 (0x58) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3DF | w2 | I2C Address | 89 (0x59) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x3E1 | w1 | Device Type | Sensor (0) | Sensor=0*; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E2 | w1 | Device Type | VCM (1) | Sensor=0; VCM=1*; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E3 | w1 | Device Type | EEPROM (2) | Sensor=0; VCM=1; EEPROM=2*; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E4 | w1 | Device Type | EEPROM_EXT1 (3) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3*; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E5 | w1 | Device Type | EEPROM_EXT2 (4) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4*; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E6 | w1 | Device Type | EEPROM_EXT3 (5) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5*; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E7 | w1 | Device Type | EEPROM_EXT4 (6) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6*; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E8 | w1 | Device Type | EEPROM_EXT5 (7) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7*; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3E9 | w1 | Device Type | EEPROM_EXT6 (8) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8*; EEPROM_EXT7=9; IO Expander=10; Flash=12 | NO |
| Setup | 0x3EA | w1 | Device Type | EEPROM_EXT7 (9) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9*; IO Expander=10; Flash=12 | NO |
| Setup | 0x3EB | w1 | Device Type | IO Expander (10) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10*; Flash=12 | NO |
| Setup | 0x3EC | w1 | Device Type | Flash (12) | Sensor=0; VCM=1; EEPROM=2; EEPROM_EXT1=3; EEPROM_EXT2=4; EEPROM_EXT3=5; EEPROM_EXT4=6; EEPROM_EXT5=7; EEPROM_EXT6=8; EEPROM_EXT7=9; IO Expander=10; Flash=12* | NO |
| Setup | 0x3EE | w1 | CRD Version | CRD-G (48) | PTC=16; CRD-D=32; CRD-G=48*; Kilshon-PPV=64; CRD-G2=80 | NO |
| Setup | 0x3EF | w1 | MIPI port | 1 (0x1) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x3F0 | w1 | LaneUsed | x4 (4) | x1=1; x2=2; x3=3; x4=4* | NO |
| Setup | 0x3F1 | w1 | EEPROM Type | ROM_NONE (0) | ROM_NONE=0*; ROM_OTP=1; ROM_EEPROM_16K_64=2; ROM_EEPROM_16K_16=3; ROM_OTP_ACPI_ACPI=4; ROM_ACPI=5; ROM_EEPROM_BRCA016GWZ=6; ROM_EEPROM_24AA32=7; ROM_EEPROM_CAT24C08=8; ROM_EEPROM_M24C64=9; ROM_EEPROM_DW9806B=10; ROM_EEPROM_CAT24C16=16; ROM_EEPROM_CAT24C64=17; ROM_EEPROM_24AA16=18 | NO |
| Setup | 0x3F2 | w1 | VCM Type | VCM_NONE (0) | VCM_NONE=0*; VCM_AD5823=1; VCM_DW9714=2; VCM_AD5816=3; VCM_DW9719=4; VCM_DW9718=5; VCM_DW9806B=6; VCM_WV517S=7; VCM_LC898122XA=8; VCM_LC898212AXB=9; VCM_RESERVED1=10; VCM_RESERVED2=11; VCM_AK7371=15; VCM_BU64297GWZ=16 | NO |
| Setup | 0x3F7 | w4 | MCLK | 19200000 (0x124F800) | Min=6000000; Max=27000000; Step=100000 | NO |
| Setup | 0x3FB | w1 | GPIO control | No Control Logic (255) | No Control Logic=255*; Control Logic 1=0; Control Logic 2=1; Control Logic 3=2; Control Logic 4=3; Control Logic 5=3; Control Logic 6=3 | NO |
| Setup | 0x3FC | w1 | Flash Support | Driver default (0) | Driver default=0*; Disabled=2; Enabled=3 | NO |
| Setup | 0x3FD | w1 | Privacy LED | Driver default (0) | Driver default=0*; ILEDA, 16mA=1; ILEDB, 2mA=2; ILEDB, 4mA=3; ILEDB, 8mA=4; ILEDB, 16mA=5 | NO |
| Setup | 0x3FE | w1 | Rotation | 0 (0) | 0=0*; 90=2; 180=4; 270=6 | NO |
| Setup | 0x3FF | w1 | PMIC Position | Position 1 (0) | Position 1=0*; Position 2=1 | NO |
| Setup | 0x400 | w1 | Voltage Rail | 3 voltage rail (0) | 3 voltage rail=0*; 2 voltage rail=1 | NO |
| Setup | 0x401 | w1 | PPR Value | 16 (0x10) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x402 | w1 | PPR Unit | 10 (0xA) | Min=0; Max=15; Step=1 | NO |
| Setup | 0x403 | w1 | Flash Driver Selection | Disabled (0) | Disabled=0*; External=1; Internal PMIC=2 | NO |
| Setup | 0x901 | w1 | PortSpeed | 0 (0) | 0=0*; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6 | NO |
| Setup | 0x95C | w1 | Lanes Clock division | 4 4 2 2 (0) | 4 4 2 2=0*; 4 4 3 1=2; 4 4 4 0=3; 8 0 2 2=4; 8 0 3 1=6; 8 0 4 0=7 | NO |

## Setup → MEBx Resolution Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| MeSetup | 0x26 | w1 | Non-UI Mode Resolution | Auto (0) | Auto=0*; 80x25=1; 100x31=2 | NO |
| MeSetup | 0x27 | w1 | UI Mode Resolution | Auto (0) | Auto=0*; 80x25=1; 100x31=2 | NO |
| MeSetup | 0x28 | w1 | Graphics Mode Resolution | Auto (0) | Auto=0*; 640x480=1; 800x600=2; 1024x768=3 | NO |

## Setup → MIPI Camera Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x65 | w1 | Control Logic 1 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x66 | w1 | Control Logic 2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x67 | w1 | Control Logic 3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x68 | w1 | Control Logic 4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x69 | w1 | Control Logic 5 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6A | w1 | Control Logic 6 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6B | w1 | Camera1 | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x6C | w1 | Camera2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6D | w1 | Camera3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x6E | w1 | Camera4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6F | w1 | Camera5 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x70 | w1 | Camera6 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x903 | w1 | CVF SUPPORT | Disabled (0) | Disabled=0*; Native IOs=1; USB Bridge=2 | NO |

## Setup → Main

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PlatformLang | 0x0 | w2 | System Language | 0x6E65 (28261) | =0; =1 | NO |

## Setup → Memory Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x136 | w1 | HOB Buffer Size | Auto (0) | Auto=0*; 1B=1; 1KB=2; Max (assuming 63KB total HOB size)=3 | NO |
| SaSetup | 0x137 | w1 | ECC Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x138 | w1 | Max TOLUD | Dynamic (0) | Dynamic=0; 1 GB=1; 1.25 GB=2; 1.5 GB=3; 1.75 GB=4; 2 GB=5; 2.25 GB=6; 2.5 GB=7; 2.75 GB=8; 3 GB=9; 3.25 GB=10; 3.5 GB=11 | NO |
| SaSetup | 0x139 | w2 | Maximum Memory Frequency | Auto (0) | Auto=0; 1067=1067; 1200=1200; 1333=1333; 1467=1467; 1733=1733; 1867=1867; 2133=2133; 2267=2267; 2533=2533; 2667=2667; 2933=2933; 3067=3067; 3333=3333; 3467=3467; 3733=3733; 3867=3867; 4133=4133; 4267=4267; 4533=4533; 4667=4667; 4933=4933; 5067=5067; 5333=5333; 5467=5467; 5733=5733; 5867=5867; 6133=6133; 6267=6267; 6533=6533; 6667=6667; 6933=6933; 7067=7067; 7467=7467; 7733=7733; 7867=7867; 8000=8000; 8133=8133; 8267=8267; 1400=1400; 1500=1500; 1700=1700; 1800=1800; 1900=1900; 2100=2100; 2200=2200; 2300=2300; 2500=2500; 2600=2600; 2700=2700; 2900=2900; 3000=3000; 3100=3100; 3300=3300; 3400=3400; 3500=3500; 3700=3700; 3800=3800; 3900=3900; 4100=4100; 4200=4200; 4300=4300; 4500=4500; 4600=4600; 4700=4700; 4900=4900; 5000=5000; 5100=5100; 5300=5300; 5400=5400; 5500=5500; 5700=5700; 5800=5800; 5900=5900; 6100=6100; 6200=6200; 6300=6300; 6500=6500; 6600=6600; 6700=6700; 6900=6900; 7000=7000; 7100=7100; 7300=7300; 7400=7400; 7500=7500; 7700=7700; 7800=7800; 7900=7900; 8400=8000; 8400=8100; 8400=8200; 1600=1600; 2000=2000; 2400=2400; 2800=2800; 3200=3200; 3600=3600; 4000=4000; 4400=4400; 4800=4800; 5200=5200; 5600=5600; 6000=6000; 6400=6400; 6800=6800; 7200=7200; 7600=7600; 8400=8400 | NO |
| SaSetup | 0x13C | w1 | Time Measure | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x13D | w1 | Fast Boot | Disabled (0) | Disabled=0; Enabled=1 | SI |
| SaSetup | 0x13E | w1 | Rank Margin Tool Per Task | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x13F | w1 | Training Tracing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x140 | w1 | Ch Hash Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x141 | w2 | Ch Hash Mask | 2096 (0x830) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x143 | w1 | Ch Hash Interleaved Bit | BIT8 (2) | BIT6=0; BIT7=1; BIT8=2*; BIT9=3; BIT10=4; BIT11=5; BIT12=6; BIT13=7 | NO |
| SaSetup | 0x144 | w1 | Per Bank Refresh | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x145 | w1 | VC1 Read Metering | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x146 | w1 | Strong Weak Leaker | 7 (0x7) | Min=1; Max=7; Step=1 | NO |
| SaSetup | 0x147 | w1 | Force Single Rank | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x148 | w1 | Lpddr Mem WL Set | Set B (1) | Set A=0; Set B=1* | NO |
| SaSetup | 0x149 | w1 | Retrain on Fast Fail | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x14A | w1 | DDR4_1DPC | Enabled (3) | Disabled=0; Enabled on DIMM0 only=1; Enabled on DIMM1 only=2; Enabled=3* | NO |
| SaSetup | 0x14B | w1 | Safe Mode Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x14C | w1 | BDAT Memory Test Type | Rank Margin Tool Rank (0) | Rank Margin Tool Rank=0*; Rank Margin Tool Bit=1; Margin 2D=2 | NO |
| SaSetup | 0x14D | w1 | Rank Margin Tool Loop Count | 0 (0x0) | Min=0; Max=32; Step=1 | NO |
| SaSetup | 0x14E | w1 | Memory Test on Warm Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x14F | w1 | Power Down Mode | Auto (255) | Auto=255*; No Power Down=0; APD=1; PPD-DLLoff=6 | NO |
| SaSetup | 0x150 | w1 | Pwr Down Idle Timer | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x151 | w1 | Page Close Idle Timeout | Enabled (0) | Enabled=0*; Disabled=1 | NO |
| SaSetup | 0x152 | w1 | In-Band ECC Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x154 | w1 | In-Band ECC Operation Mode | 2 (2) | 0=0; 1=1; 2=2* | NO |
| SaSetup | 0x155 | w1 | IBECC Protect Region 0 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x156 | w1 | IBECC Protect Region 1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x157 | w1 | IBECC Protect Region 2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x158 | w1 | IBECC Protect Region 3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x159 | w1 | IBECC Protect Region 4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x15A | w1 | IBECC Protect Region 5 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x15B | w1 | IBECC Protect Region 6 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x15C | w1 | IBECC Protect Region 7 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x15D | w2 | Protected Region 0 BASE | 16 (0x10) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x15F | w2 | Protected Region 1 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x161 | w2 | Protected Region 2 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x163 | w2 | Protected Region 3 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x165 | w2 | Protected Region 4 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x167 | w2 | Protected Region 5 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x169 | w2 | Protected Region 6 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x16B | w2 | Protected Region 7 BASE | 16383 (0x3FFF) | Min=0; Max=16383; Step=1 | NO |
| SaSetup | 0x16D | w2 | Protected Region 0 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x16F | w2 | Protected Region 1 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x171 | w2 | Protected Region 2 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x173 | w2 | Protected Region 3 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x175 | w2 | Protected Region 4 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x177 | w2 | Protected Region 5 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x179 | w2 | Protected Region 6 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x17B | w2 | Protected Region 7 MASK | 16383 (0x3FFF) | Min=1; Max=16383; Step=1 | NO |
| SaSetup | 0x17D | w1 | SA GV | Enabled (5) | Disabled=0; Fixed to 1st Point=1; Fixed to 2nd Point=2; Fixed to 3rd Point=3; Fixed to 4th Point=4; Enabled=5* | NO |
| SaSetup | 0x17E | w2 | First Point Frequency | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x180 | w2 | Second Point Frequency | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x182 | w2 | Third Point Frequency | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x184 | w2 | Fourth Point Frequency | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x186 | w1 | First Point Gear | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| SaSetup | 0x187 | w1 | Second Point Gear | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| SaSetup | 0x188 | w1 | Third Point Gear | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| SaSetup | 0x189 | w1 | Fourth Point Gear | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| SaSetup | 0x18A | w1 | Sets the gear ratio when SAGV is disabled | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| SaSetup | 0x1BB | w1 | Memory Scrambler | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1BC | w1 | Force ColdReset | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x1BD | w1 | Controller 0, Channel 0 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1BE | w1 | Controller 0, Channel 1 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1BF | w1 | Controller 0, Channel 2 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1C0 | w1 | Controller 0, Channel 3 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1C1 | w1 | Controller 1, Channel 0 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1C2 | w1 | Controller 1, Channel 1 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1C3 | w1 | Controller 1, Channel 2 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1C4 | w1 | Controller 1, Channel 3 DIMM Control | Enable both DIMMs (0) | Enable both DIMMs=0*; Disable DIMM0=1; Disable DIMM1=2; Disable both DIMMs=3 | NO |
| SaSetup | 0x1C5 | w1 | Memory Remap | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x1C6 | w1 | MRC ULT Safe Config | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1C7 | w1 | LPDDR DqDqs Re-Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1C8 | w1 | Enable RH Prevention | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1C9 | w1 | Row Hammer Solution | 2x Refresh (1) | 2x Refresh=1* | NO |
| SaSetup | 0x1CA | w1 | RH Activation Probability | 1/2^11 (11) | 1/2^1=1; 1/2^2=2; 1/2^3=3; 1/2^4=4; 1/2^5=5; 1/2^6=6; 1/2^7=7; 1/2^8=8; 1/2^9=9; 1/2^10=10; 1/2^11=11*; 1/2^12=12; 1/2^13=13; 1/2^14=14; 1/2^15=15 | NO |
| SaSetup | 0x1CC | w1 | Exit On Failure (MRC) | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1CD | w1 | New Features 1 - MRC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1CE | w1 | New Features 2 - MRC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x380 | w1 | Ch Hash Override POR settings | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x41A | w2 | Vddq Voltage Override | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x426 | w1 | Extended Bank Hashing | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x429 | w1 | In-Band ECC Error Injection | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x42F | w1 | DDR MEMORY DOWN Config | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x43E | w1 | Override Performance Downgrade for Mixed Memory | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x43F | w1 | Refresh Watermarks | High (1) | High=1*; Low=0 | NO |

## Setup → Memory Overclocking Menu

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x3 | w2 | Memory Voltage | 1.20 Volts (1200) | Default=0*; 0.50 Volts=500; 0.60 Volts=600; 1.10 Volts=1100; 1.20 Volts=1200; 1.25 Volts=1250; 1.30 Volts=1300; 1.35 Volts=1350; 1.40 Volts=1400; 1.45 Volts=1450; 1.50 Volts=1500; 1.55 Volts=1550; 1.60 Volts=1600; 1.65 Volts=1650 | SI |
| SaSetup | 0xC | w1 | Memory Reference Clock | 133 (0) | 133=0*; 100=1 | NO |
| SaSetup | 0xE | w1 | Memory Ratio | 20 (0x14) | Min=0; Max=84; Step=1 | SI |
| SaSetup | 0x10 | w1 | tCL | 19 (0x13) | Min=0; Max=40; Step=1 | SI |
| SaSetup | 0x11 | w1 | tCWL | 18 (0x12) | Min=0; Max=35; Step=1 | SI |
| SaSetup | 0x12 | w2 | tFAW | 28 (0x1C) | Min=0; Max=127; Step=1 | SI |
| SaSetup | 0x14 | w2 | tRAS | 43 (0x2B) | Min=0; Max=100; Step=1 | SI |
| SaSetup | 0x16 | w1 | tRCD/tRP | 19 (0x13) | Min=0; Max=63; Step=1 | SI |
| SaSetup | 0x17 | w2 | tREFI | 10400 (0x28A0) | Min=0; Max=65535; Step=1 | SI |
| SaSetup | 0x19 | w2 | tRFC | 467 (0x1D3) | Min=0; Max=1023; Step=1 | SI |
| SaSetup | 0x1B | w1 | tRRD | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| SaSetup | 0x1C | w1 | tRTP | 10 (0xA) | Min=0; Max=16; Step=1 | SI |
| SaSetup | 0x1D | w1 | tWR | 20 (20) | Auto=0*; 3=3; 5=5; 6=6; 7=7; 8=8; 10=10; 12=12; 13=13; 14=14; 15=15; 16=16; 17=17; 18=18; 19=19; 20=20; 21=21; 22=22; 24=24; 25=25; 26=26; 28=28; 29=29; 30=30; 32=32; 34=34; 38=38; 40=40; 44=44 | SI |
| SaSetup | 0x1E | w1 | tWTR | 0 (0x0) | Min=0; Max=28; Step=1 | NO |
| SaSetup | 0x1F | w1 | NMode | 1 (0x1) | Min=0; Max=2; Step=1 | SI |
| SaSetup | 0x13B | w1 | Memory profile | Default profile (0) | Default profile=0*; Custom profile=1; XMP profile 1=2; XMP profile 2=3 | NO |
| SaSetup | 0x427 | w1 | Dynamic Memory Timings | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x430 | w1 | Realtime Memory OverClock | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → Memory Power and Thermal Throttling

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x1AB | w1 | DDR PowerDown and idle counter | BIOS (1) | PCODE=0; BIOS=1* | NO |
| SaSetup | 0x1AC | w1 | For LPDDR Only: DDR PowerDown and idle counter | BIOS (1) | PCODE=0; BIOS=1* | NO |
| SaSetup | 0x1AD | w1 | REFRESH_2X_MODE | Disabled (0) | Disabled=0*; 1- Enabled for WARM or HOT=1; 2- Enabled HOT only=2 | NO |
| SaSetup | 0x1AF | w1 | SelfRefresh Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1B0 | w2 | SelfRefresh IdleTimer | 512 (0x200) | Min=512; Max=65535; Step=1 | NO |
| SaSetup | 0x1B2 | w1 | Throttler CKEMin Defeature | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x1B3 | w1 | Throttler CKEMin Timer | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| SaSetup | 0x1B4 | w1 | For LPDDR Only: Throttler CKEMin Defeature | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x1B5 | w1 | For LPDDR Only: Throttler CKEMin Timer | 0 (0x0) | Min=0; Max=255; Step=1 | NO |

## Setup → Memory Thermal Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x1B6 | w1 | Memory Thermal Management | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1B7 | w1 | PECI Injected Temperature | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1B8 | w1 | EXTTS# via TS-on-Board | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1B9 | w1 | EXTTS# via TS-on-DIMM | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1BA | w1 | Virtual Temperature Sensor (VTS) | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → Memory Training Algorithms

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x18B | w1 | Early Command Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x18C | w1 | SenseAmp Offset Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x18D | w1 | Early ReadMPR Timing Centering 2D | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x18E | w1 | Read MPR Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x18F | w1 | Receive Enable Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x190 | w1 | Jedec Write Leveling | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x191 | w1 | Early Write Time Centering 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x192 | w1 | Early Read Time Centering 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x193 | w1 | Write Timing Centering 1D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x194 | w1 | Write Voltage Centering 1D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x195 | w1 | Read Timing Centering 1D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x196 | w1 | Dimm ODT Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x197 | w1 | DIMM RON Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x198 | w1 | Write Drive Strength/Equalization 2D* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x199 | w1 | Write Slew Rate Training* | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x19A | w1 | Read ODT Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x19B | w1 | Read Equalization Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x19C | w1 | Read Amplifier Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x19D | w1 | Write Timing Centering 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x19E | w1 | Read Timing Centering 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x19F | w1 | Command Voltage Centering | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1A0 | w1 | Write Voltage Centering 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1A1 | w1 | Read Voltage Centering 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1A2 | w1 | Late Command Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1A3 | w1 | Round Trip Latency | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1A4 | w1 | Turn Around Timing Training | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1A5 | w1 | Rank Margin Tool | Disabled (0) | Disabled=0; Enabled=1 | NO |
| SaSetup | 0x1A6 | w1 | Memory Test | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1A7 | w1 | DIMM SPD Alias Test | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1A8 | w1 | Receive Enable Centering 1D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1A9 | w1 | Retrain Margin Check | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1AA | w1 | Write Drive Strength Up/Dn independently | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1CB | w1 | Max RTT_WR | ODT Off (0) | ODT Off=0*; 120 Ohms=1 | NO |
| SaSetup | 0x1CF | w1 | Read Voltage Centering 1D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D0 | w1 | TxDqTCO Comp Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D1 | w1 | TxDqsTCO Comp Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D2 | w1 | VccDLL Bypass Training | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1D3 | w1 | ClkTCO Comp Training* | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1D4 | w1 | CMD/CTL DS & E 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D5 | w1 | CMD CTL CLK Slew Rate | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D6 | w1 | CMD/CTL Drive Strength Up/Dn 2D | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D7 | w1 | DIMM CA ODT Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1D8 | w1 | PanicVttDnLp Training* | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1D9 | w1 | Read Vref Decap Training* | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1DA | w1 | Vddq Training | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x1DB | w1 | Duty Cycle Correction Training | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1DC | w1 | Rank Margin Tool Per Bit | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x391 | w1 | PDA Enumeration | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x41E | w1 | Margin Check Limit | L1 (1) | Disabled=0; L1=1*; L2=2; Both=3 | NO |
| SaSetup | 0x41F | w2 | Margin Limit Check L2 | 100 (0x64) | Min=1; Max=300; Step=1 | NO |
| SaSetup | 0x425 | w1 | Write0 | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Network Stack Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| NetworkStackVar | 0x0 | w1 | Network Stack | Enabled (1) | Disabled=0; Enabled=1 | SI |
| NetworkStackVar | 0x1 | w1 | IPv4 PXE Support | Enabled (1) | Disabled=0; Enabled=1 | SI |
| NetworkStackVar | 0x2 | w1 | IPv6 PXE Support | Enabled (1) | Disabled=0; Enabled=1 | SI |
| NetworkStackVar | 0x4 | w1 | PXE boot wait time | 0 (0x0) | Min=0; Max=5; Step=1 | NO |
| NetworkStackVar | 0x5 | w1 | Media detect count | 1 (0x1) | Min=1; Max=50; Step=1 | NO |
| NetworkStackVar | 0x6 | w1 | IPv4 HTTP Support | Disabled (0) | Disabled=0; Enabled=1 | NO |
| NetworkStackVar | 0x7 | w1 | IPv6 HTTP Support | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → OEM Flags Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| MeSetup | 0x17 | w1 | MEBx hotkey Pressed | Disabled (0) | Disabled=0; Enabled=1 | NO |
| MeSetup | 0x18 | w1 | MEBx Selection Screen | Disabled (0) | Disabled=0; Enabled=1 | NO |
| MeSetup | 0x19 | w1 | Hide Unconfigure ME Confirmation Prompt | Disabled (0) | Disabled=0; Enabled=1 | NO |
| MeSetup | 0x1A | w1 | MEBx OEM Debug Menu Enable | Disabled (0) | Disabled=0; Enabled=1 | NO |
| MeSetup | 0x1B | w1 | Unconfigure ME | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → OEM variable and Object

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x625 | w1 | PPCC Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x626 | w1 | ARTG Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x627 | w1 | PMAX Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x628 | w1 | _TMP 1 Object | Disabled (1) | Disabled=1*; Enabled=0 | NO |
| Setup | 0x629 | w1 | _TMP 2 Object | Disabled (1) | Disabled=1*; Enabled=0 | NO |
| Setup | 0x62A | w1 | _TMP 3 Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x62B | w1 | _TMP 4 Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x62C | w1 | _TMP 5 Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x62D | w1 | _TMP 6 Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x62E | w1 | _TMP 7 Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x62F | w1 | _TMP 8 Object | Enabled (0) | Disabled=1; Enabled=0* | NO |
| Setup | 0x630 | w1 | Optional Objects | Disabled (1) | Disabled=1*; Enabled=0 | NO |
| Setup | 0x631 | w1 | Design Variable 0 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x632 | w1 | Design Variable 1 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x633 | w1 | Design Variable 2 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x634 | w1 | Design Variable 3 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x635 | w1 | Design Variable 4 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x636 | w1 | Design Variable 5 | 0 (0x0) | Min=0; Max=255; Step=1 | NO |

## Setup → One Click Recovery(OCR) Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| MeSetup | 0x31 | w1 | OCR Https Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| MeSetup | 0x32 | w1 | OCR PBA Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| MeSetup | 0x33 | w1 | OCR Windows Recovery Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |
| MeSetup | 0x34 | w1 | OCR Disable Secure Boot | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → OverClocking Performance Menu

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x135 | w1 | OverClocking Feature | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| CpuSetup | 0x175 | w1 | BCLK Aware Adaptive Voltage | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x176 | w1 | FIVR Faults | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x177 | w1 | FIVR Efficiency | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x19D | w2 | Per-core HT Disable | 0 (0x0) | Min=0; Max=255; Step=1 | NO |
| CpuSetup | 0x22B | w4 | VccIn Voltage Override | 0 (0x0) | Min=0; Max=3000; Step=1 | NO |
| CpuSetup | 0x233 | w4 | CPU BCLK OC Frequency | 0 (0x0) | Min=0; Max=50000; Step=1 | NO |
| CpuSetup | 0x237 | w4 | Ring CCF AutoGV Down | Fused default (1) | Disabled=0; Fused default=1* | NO |
| CpuSetup | 0x240 | w2 | VccIn Max Limit | 0 (0x0) | Min=0; Max=3000; Step=1 | NO |
| CpuSetup | 0x242 | w2 | VccIO Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| CpuSetup | 0x248 | w1 | Boost Vref Reference Voltage | 0.7V (0) | 0.7V=0*; 1.0V=1 | NO |
| PchSetup | 0x24 | w1 | WDT Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → PCH-IO Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x4 | w1 | DeepSx Power Policies | Disabled (0) | Disabled=0*; Enabled in S4-S5/Battery=3; Enabled in S5/Battery=1; Enabled in S4-S5=4; Enabled in S5=2 | NO |
| PchSetup | 0x5 | w1 | LAN Wake From DeepSx | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| PchSetup | 0x6 | w1 | Disable DSX ACPRESENT PullDown | Disabled (0) | Enabled=1; Disabled=0 | NO |
| PchSetup | 0x9 | w1 | PCH LAN Controller | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| PchSetup | 0xC | w1 | Wake on LAN Enable | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| PchSetup | 0xD | w1 | SLP_LAN# Low on DC Power | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| PchSetup | 0xE | w1 | Wake on WLAN and BT Enable | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0xF | w1 | DeepSx Wake on WLAN and BT Enable | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0x10 | w1 | PCH Energy Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x11 | w1 | Enable TCO Timer | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x12 | w1 | Compatible Revision ID | Disabled (0) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x13 | w1 | LPM S0i2.0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x14 | w1 | LPM S0i2.1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15 | w1 | LPM S0i2.2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16 | w1 | LPM S0i3.0 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17 | w1 | LPM S0i3.1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x18 | w1 | LPM S0i3.2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x19 | w1 | LPM S0i3.3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1A | w1 | LPM S0i3.4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E | w1 | PS_ON Enable | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0x1F | w1 | High Precision Timer | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x20 | w1 | State After G3 | S5 State (1) | S0 State=0; S5 State=1* | NO |
| PchSetup | 0x21 | w1 | Port 80h Redirection | LPC Bus (0) | LPC Bus=0*; PCIE Bus=1 | NO |
| PchSetup | 0x22 | w1 | Enhance Port 80h LPC Decoding | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x23 | w1 | Pcie Pll SSC | Auto (255) | Auto=255*; 0.0%=0; 0.1%=1; 0.2%=2; 0.3%=3; 0.4%=4; 0.5%=5; 0.6%=6; 0.7%=7; 0.8%=8; 0.9%=9; 1.0%=10; 1.1%=11; 1.2%=12; 1.3%=13; 1.4%=14; 1.5%=15; 1.6%=16; 1.7%=17; 1.8%=18; 1.9%=19; 2.0%=20; Disable=254 | NO |
| PchSetup | 0x25 | w1 | S0ix Auto Demotion | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| PchSetup | 0x26 | w1 | Latch Events C10 Exit | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0x46E | w1 | IEH Mode | Bypass Mode (0) | Bypass Mode=0*; Enabled=1 | NO |
| PchSetup | 0x5FF | w1 | IOAPIC 24-119 Entries | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x600 | w1 | Enable 8254 Clock Gate | Enabled In Runtime and S3 Resume (2) | Disabled=0; Enabled=1; Enabled In Runtime and S3 Resume=2* | NO |
| PchSetup | 0x601 | w1 | PCH Cross Throttling | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x67F | w1 | LGMR | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0x680 | w1 | HOST_C10 reporting to Slave | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x681 | w1 | SPD Write Disable | TRUE (1) | TRUE=1*; FALSE=0 | NO |
| PchSetup | 0x682 | w1 | Lock PCH Sideband Access | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x683 | w1 | Flash Protection Range Registers (FPRR) | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6B0 | w1 | OS IDLE Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6B1 | w1 | Legacy IO Low Latency | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6B7 | w1 | Hybrid Storage Detection and Configuration Mode | Dynamic Configuration for Hybrid Storage Enable (1) | Dynamic Configuration for Hybrid Storage Enable=1*; Disabled=0 | NO |
| PchSetup | 0x6BF | w1 | C10 Dynamic threshold adjustment | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6C2 | w1 | Extended BIOS Range Decode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6C5 | w1 | IOTG PLL SSCEN (CPU Side SSC) | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x5B | w1 | Sensor Hub Type | None (0) | None=0*; I2C Sensor Hub=1; USB Sensor Hub=2 | NO |

## Setup → PCI Express Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xD5 | w1 | Port8xh Decode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xD6 | w1 | Port8xh Decode Port# | 0 (0x0) | Min=0; Max=23; Step=1 | NO |
| PchSetup | 0xD7 | w1 | Peer Memory Write Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xD8 | w1 | Compliance Test Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x339 | w1 | PCIe function swap | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x469 | w1 | DMI Link ASPM Control | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| SaSetup | 0x240 | w1 | Fia Programming | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x241 | w1 | PCI Express Clock Gating | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x242 | w1 | PCI Express Power Gating | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x243 | w1 | Compliance Test Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x244 | w1 | PCIe function swap | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2C0 | w1 | Assertion on Link Down GPIOs | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2C1 | w1 | Enable ClockReq Messaging | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x2C2 | w1 | PCI Express Slot Selection | M2 (1) | M2=1*; CEMx4 slot=0 | NO |
| SaSetup | 0x367 | w1 | InvalidId | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x415 | w1 | CDR Relock for PEG60 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x416 | w1 | CDR Relock for PEG10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x431 | w1 | PCIE Resizable BAR Support | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x432 | w1 | NewFOM for PEG60 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x433 | w1 | NewFOM for PEG10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x988 | w1 | Enable RST GPIO Delay | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| Setup | 0x989 | w2 | RST GPIO Delay | 100 (0x64) | Min=0; Max=1000; Step=1 | NO |

## Setup → PCI Express Gen3 Eq Lanes

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x218 | w1 | PCIE1   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x219 | w1 | PCIE2   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21A | w1 | PCIE3   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21B | w1 | PCIE4   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21C | w1 | PCIE5   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21D | w1 | PCIE6   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21E | w1 | PCIE7   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21F | w1 | PCIE8   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x220 | w1 | PCIE9   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x221 | w1 | PCIE10  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x222 | w1 | PCIE11  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x223 | w1 | PCIE12  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x224 | w1 | PCIE13  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x225 | w1 | PCIE14  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x226 | w1 | PCIE15  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x227 | w1 | PCIE16  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x228 | w1 | PCIE17  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x229 | w1 | PCIE18  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22A | w1 | PCIE19  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22B | w1 | PCIE20  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22C | w1 | PCIE1   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22D | w1 | PCIE2   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22E | w1 | PCIE3   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22F | w1 | PCIE4   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x230 | w1 | PCIE5   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x231 | w1 | PCIE6   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x232 | w1 | PCIE7   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x233 | w1 | PCIE8   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x234 | w1 | PCIE9   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x235 | w1 | PCIE10  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x236 | w1 | PCIE11  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x237 | w1 | PCIE12  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x238 | w1 | PCIE13  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x239 | w1 | PCIE14  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23A | w1 | PCIE15  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23B | w1 | PCIE16  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23C | w1 | PCIE17  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23D | w1 | PCIE18  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23E | w1 | PCIE19  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23F | w1 | PCIE29  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |

## Setup → PCI Express Root Port 0

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0xCF | w1 | PTM | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0xD3 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xD7 | w1 | Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xDB | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xDF | w2 | Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xE7 | w1 | Non Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xEB | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xEF | w2 | Non Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xF7 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFB | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → PCI Express Root Port 1

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xF9 | w1 | PCI Express Root Port 1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x111 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x129 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x141 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x159 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x171 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x189 | w1 | CTO | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1B9 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D1 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E9 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x201 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x219 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x231 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x249 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x261 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x279 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x291 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2A9 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C1 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D9 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F1 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x309 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x361 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x379 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x391 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3A9 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C1 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3D9 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3F1 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x421 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x451 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x46F | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x487 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4B7 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0xD0 | w1 | PTM | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0xD4 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xD8 | w1 | Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xDC | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xE1 | w2 | Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xE8 | w1 | Non Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xEC | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xF1 | w2 | Non Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xF8 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFC | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x214 | w1 | PCI Express Root Port 1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2C3 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2C7 | w1 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2CB | w1 | PME SCI | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x2CF | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2D3 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2D7 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2DB | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2DF | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E3 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E7 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2EB | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2EF | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F3 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F7 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2FB | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2FF | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x303 | w1 | Gen3 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x307 | w1 | Gen4 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x30B | w1 | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x30F | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x313 | w1 | UPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x317 | w1 | DPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x31B | w1 | UPTP | 8 (0x8) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x31F | w1 | DPTP | 9 (0x9) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x323 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x327 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x32F | w1 | VC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x333 | w1 | Multi-VC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x33B | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x33F | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x343 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x347 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x34B | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x353 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x357 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x35B | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x363 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x383 | w1 | FOM Scoreboard Control Policy | Auto (0) | Auto=0*; Gen3=1; Gen4=2; Gen3/Gen4=3 | NO |
| SaSetup | 0x38A | w1 | P2P Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x436 | w1 | IOTG Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → PCI Express Root Port 10

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x102 | w1 | PCI Express Root Port 10 | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| PchSetup | 0x11A | w1 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x132 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x14A | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x162 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17A | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C2 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1DA | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F2 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x20A | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x222 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x23A | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x252 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x26A | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x282 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x29A | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B2 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2CA | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E2 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2FA | w1 | Connection Type | Slot (1) | Built-in=0*; Slot=1 | SI |
| PchSetup | 0x31B | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x36A | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x382 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x39A | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B2 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3CA | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E2 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x403 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x433 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x45A | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x478 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x499 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C0 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 11

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x103 | w1 | PCI Express Root Port 11 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x11B | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x133 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x14B | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x163 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17B | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C3 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1DB | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F3 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x20B | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x223 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x23B | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x253 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x26B | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x283 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x29B | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B3 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2CB | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E3 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2FB | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x31D | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x36B | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x383 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x39B | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B3 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3CB | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E3 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x405 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x435 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x45B | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x479 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x49B | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C1 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 12

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x104 | w1 | PCI Express Root Port 12 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x11C | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x134 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x14C | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x164 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17C | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C4 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1DC | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F4 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x20C | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x224 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x23C | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x254 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x26C | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x284 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x29C | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B4 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2CC | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E4 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2FC | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x31F | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x36C | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x384 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x39C | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B4 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3CC | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E4 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x407 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x437 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x45C | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x47A | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x49D | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C2 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 13

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x105 | w1 | PCI Express Root Port 13 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x11D | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x135 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x14D | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x165 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17D | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C5 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1DD | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F5 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x20D | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x225 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x23D | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x255 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x26D | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x285 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x29D | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B5 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2CD | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E5 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2FD | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x321 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x36D | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x385 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x39D | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B5 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3CD | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E5 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x409 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x439 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x45D | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x47B | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x49F | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C3 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 14

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x106 | w1 | PCI Express Root Port 14 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x11E | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x136 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x14E | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x166 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17E | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C6 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1DE | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F6 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x20E | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x226 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x23E | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x256 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x26E | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x286 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x29E | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B6 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2CE | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E6 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2FE | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x323 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x36E | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x386 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x39E | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B6 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3CE | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E6 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x40B | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x43B | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x45E | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x47C | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4A1 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C4 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 15

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x107 | w1 | PCI Express Root Port 15 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x11F | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x137 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x14F | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x167 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x17F | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C7 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1DF | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F7 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x20F | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x227 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x23F | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x257 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x26F | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x287 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x29F | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B7 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2CF | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E7 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2FF | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x325 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x36F | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x387 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x39F | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B7 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3CF | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E7 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x40D | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x43D | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x45F | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x47D | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4A3 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C5 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 16

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x108 | w1 | PCI Express Root Port 16 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x120 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x138 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x150 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x168 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x180 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C8 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E0 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F8 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x210 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x228 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x240 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x258 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x270 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x288 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A0 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B8 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D0 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E8 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x300 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x327 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x370 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x388 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A0 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B8 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D0 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E8 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x40F | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x43F | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x460 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x47E | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4A5 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C6 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 17

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x109 | w1 | PCI Express Root Port 17 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x121 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x139 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x151 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x169 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x181 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C9 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E1 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F9 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x211 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x229 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x241 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x259 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x271 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x289 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A1 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B9 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D1 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E9 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x301 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x329 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x371 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x389 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A1 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B9 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D1 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E9 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x411 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x441 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x461 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x47F | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4A7 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C7 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 18

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x10A | w1 | PCI Express Root Port 18 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x122 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x13A | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x152 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16A | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x182 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1CA | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E2 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1FA | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x212 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x22A | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x242 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x25A | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x272 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x28A | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A2 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2BA | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D2 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2EA | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x302 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x32B | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x372 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38A | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A2 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3BA | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D2 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3EA | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x413 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x443 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x462 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x480 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4A9 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C8 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 19

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x10B | w1 | PCI Express Root Port 19 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x123 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x13B | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x153 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16B | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x183 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1CB | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E3 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1FB | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x213 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x22B | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x243 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x25B | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x273 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x28B | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A3 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2BB | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D3 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2EB | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x303 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x32D | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x373 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38B | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A3 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3BB | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D3 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3EB | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x415 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x445 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x463 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x481 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4AB | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4C9 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 2

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xFA | w1 | PCI Express Root Port 2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x112 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x12A | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x142 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15A | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x172 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x18A | w1 | CTO | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1BA | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D2 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1EA | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x202 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x21A | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x232 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x24A | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x262 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x27A | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x292 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2AA | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C2 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2DA | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F2 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x30B | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x362 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x37A | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x392 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3AA | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C2 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3DA | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3F3 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x423 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x452 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x470 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x489 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4B8 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0xD1 | w1 | PTM | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0xD5 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xD9 | w1 | Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xDD | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xE3 | w2 | Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xE9 | w1 | Non Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xED | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xF3 | w2 | Non Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xF9 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFD | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x215 | w1 | PCI Express Root Port 2 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2C4 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2C8 | w1 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2CC | w1 | PME SCI | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x2D0 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2D4 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2D8 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2DC | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E0 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E4 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E8 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2EC | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F0 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F4 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F8 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2FC | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x300 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x304 | w1 | Gen3 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x308 | w1 | Gen4 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x30C | w1 | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x310 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x314 | w1 | UPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x318 | w1 | DPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x31C | w1 | UPTP | 8 (0x8) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x320 | w1 | DPTP | 9 (0x9) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x324 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x329 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x330 | w1 | VC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x334 | w1 | Multi-VC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x33C | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x340 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x344 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x348 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x34D | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x354 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x358 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x35D | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x364 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x384 | w1 | FOM Scoreboard Control Policy | Auto (0) | Auto=0*; Gen3=1; Gen4=2; Gen3/Gen4=3 | NO |
| SaSetup | 0x38B | w1 | P2P Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x437 | w1 | IOTG Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → PCI Express Root Port 20

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x10C | w1 | PCI Express Root Port 20 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x124 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x13C | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x154 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16C | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x184 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1CC | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E4 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1FC | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x214 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x22C | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x244 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x25C | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x274 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x28C | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A4 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2BC | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D4 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2EC | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x304 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x32F | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x374 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38C | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A4 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3BC | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D4 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3EC | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x417 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x447 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x464 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x482 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4AD | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4CA | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 21

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x10D | w1 | PCI Express Root Port 21 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x125 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x13D | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x155 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16D | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x185 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1CD | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E5 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1FD | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x215 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x22D | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x245 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x25D | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x275 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x28D | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A5 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2BD | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D5 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2ED | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x305 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x331 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x375 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38D | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A5 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3BD | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D5 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3ED | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x419 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x449 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x465 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x483 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4AF | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4CB | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 22

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x10E | w1 | PCI Express Root Port 22 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x126 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x13E | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x156 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16E | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x186 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1CE | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E6 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1FE | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x216 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x22E | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x246 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x25E | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x276 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x28E | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A6 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2BE | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D6 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2EE | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x306 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x333 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x376 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38E | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A6 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3BE | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D6 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3EE | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x41B | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x44B | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x466 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x484 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4B1 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4CC | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 23

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x10F | w1 | PCI Express Root Port 23 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x127 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x13F | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x157 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x16F | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x187 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1CF | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E7 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1FF | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x217 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x22F | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x247 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x25F | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x277 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x28F | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A7 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2BF | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D7 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2EF | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x307 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x335 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x377 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38F | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A7 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3BF | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D7 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3EF | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x41D | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x44D | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x467 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x485 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4B3 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4CD | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 24

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x110 | w1 | PCI Express Root Port 24 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x128 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x140 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x158 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x170 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x188 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D0 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1E8 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x200 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x218 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x230 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x248 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x260 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x278 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x290 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2A8 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C0 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D8 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F0 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x308 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x337 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x378 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x390 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x3A8 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3C0 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3D8 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3F0 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x41F | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x44F | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x468 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x486 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x4B5 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4CE | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 3

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xFB | w1 | PCI Express Root Port 3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x113 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x12B | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x143 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15B | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x173 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x18B | w1 | CTO | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1BB | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D3 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1EB | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x203 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x21B | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x233 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x24B | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x263 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x27B | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x293 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2AB | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C3 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2DB | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F3 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x30D | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x363 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x37B | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x393 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3AB | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C3 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3DB | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3F5 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x425 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x453 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x471 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x48B | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4B9 | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0xD2 | w1 | PTM | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0xD6 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xDA | w1 | Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xDE | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xE5 | w2 | Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xEA | w1 | Non Snoop Latency Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xEE | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0xF5 | w2 | Non Snoop Latency Value | 200 (0xC8) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0xFA | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFE | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x216 | w1 | PCI Express Root Port 3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2C5 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2C9 | w1 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2CD | w1 | PME SCI | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x2D1 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2D5 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2D9 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2DD | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E1 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E5 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E9 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2ED | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F1 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F5 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F9 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2FD | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x301 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x305 | w1 | Gen3 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x309 | w1 | Gen4 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x30D | w1 | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x311 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x315 | w1 | UPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x319 | w1 | DPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x31D | w1 | UPTP | 8 (0x8) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x321 | w1 | DPTP | 9 (0x9) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x325 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x32B | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x331 | w1 | VC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x335 | w1 | Multi-VC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x33D | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x341 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x345 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x349 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x34F | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x355 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x359 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x35F | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x365 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x385 | w1 | FOM Scoreboard Control Policy | Auto (0) | Auto=0*; Gen3=1; Gen4=2; Gen3/Gen4=3 | NO |
| SaSetup | 0x38C | w1 | P2P Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x438 | w1 | IOTG Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → PCI Express Root Port 4

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xFC | w1 | PCI Express Root Port 4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x114 | w1 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x12C | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x144 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15C | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x174 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x18C | w1 | CTO | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1BC | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D4 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1EC | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x204 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x21C | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x234 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x24C | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x264 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x27C | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x294 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2AC | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C4 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2DC | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F4 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x30F | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x364 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x37C | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x394 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3AC | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C4 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3DC | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3F7 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x427 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x454 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x472 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x48D | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4BA | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0x217 | w1 | PCI Express Root Port 4 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2C6 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2CA | w1 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2CE | w1 | PME SCI | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x2D2 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2D6 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2DA | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2DE | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E2 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2E6 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2EA | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2EE | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F2 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2F6 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x2FA | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2FE | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x302 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x306 | w1 | Gen3 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x30A | w1 | Gen4 Eq Phase3 Method | Hardware (1) | Hardware=1*; Static Coeff.=4 | NO |
| SaSetup | 0x30E | w1 | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x312 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x316 | w1 | UPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x31A | w1 | DPTP | 7 (0x7) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x31E | w1 | UPTP | 8 (0x8) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x322 | w1 | DPTP | 9 (0x9) | Min=0; Max=10; Step=1 | NO |
| SaSetup | 0x326 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x32D | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x332 | w1 | VC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x336 | w1 | Multi-VC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x33E | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x342 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x346 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x34A | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x351 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x356 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| SaSetup | 0x35A | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| SaSetup | 0x361 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x366 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x386 | w1 | FOM Scoreboard Control Policy | Auto (0) | Auto=0*; Gen3=1; Gen4=2; Gen3/Gen4=3 | NO |
| SaSetup | 0x38D | w1 | P2P Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x439 | w1 | IOTG Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → PCI Express Root Port 5

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xFD | w1 | PCI Express Root Port 5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x115 | w1 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x12D | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x145 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15D | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x175 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1BD | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D5 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1ED | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x205 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x21D | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x235 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x24D | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x265 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x27D | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x295 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2AD | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C5 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2DD | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F5 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x311 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x365 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x37D | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x395 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3AD | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C5 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3DD | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3F9 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x429 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x455 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x473 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x48F | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4BB | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 6

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xFE | w1 | PCI Express Root Port 6 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x116 | w1 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x12E | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x146 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15E | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x176 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1BE | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D6 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1EE | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x206 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x21E | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x236 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x24E | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x266 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x27E | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x296 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2AE | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C6 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2DE | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F6 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x313 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x366 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x37E | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x396 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3AE | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C6 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3DE | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3FB | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x42B | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x456 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x474 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x491 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4BC | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 7

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xFF | w1 | PCI Express Root Port 7 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x117 | w1 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x12F | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x147 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x15F | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x177 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1BF | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D7 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1EF | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x207 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x21F | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x237 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x24F | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x267 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x27F | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x297 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2AF | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C7 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2DF | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F7 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x315 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x367 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x37F | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x397 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3AF | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C7 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3DF | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3FD | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x42D | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x457 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x475 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x493 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4BD | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 8

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x100 | w1 | PCI Express Root Port 8 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x118 | w1 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x130 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x148 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x160 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x178 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C0 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D8 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F0 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x208 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x220 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x238 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x250 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x268 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x280 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x298 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B0 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C8 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E0 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F8 | w1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x317 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x368 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x380 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x398 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B0 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C8 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E0 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3FF | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x42F | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x458 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x476 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x495 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4BE | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCI Express Root Port 9

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x101 | w1 | PCI Express Root Port 9 | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| PchSetup | 0x131 | w1 | URR | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x149 | w1 | FER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x161 | w1 | NFER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x179 | w1 | CER | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1C1 | w1 | SEFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1D9 | w1 | SENFE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x1F1 | w1 | SECE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x209 | w1 | PME SCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x221 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x239 | w1 | Advanced Error Reporting | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x251 | w1 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x269 | w1 | Transmitter Half Swing | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x281 | w1 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x299 | w1 | ACS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B1 | w1 | PTM | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2C9 | w1 | DPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E1 | w1 | EDPC | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2F9 | w1 | Connection Type | Slot (1) | Built-in=0*; Slot=1 | SI |
| PchSetup | 0x319 | w2 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x369 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x381 | w1 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x399 | w1 | Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3B1 | w1 | Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x3C9 | w1 | Non Snoop Latency Override | Auto (2) | Disabled=0; Manual=1; Auto=2* | NO |
| PchSetup | 0x3E1 | w1 | Non Snoop Latency Multiplier | 1024 ns (2) | 1 ns=0; 32 ns=1; 1024 ns=2*; 32768 ns=3; 1048576 ns=4; 33554432 ns=5 | NO |
| PchSetup | 0x401 | w2 | Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x431 | w2 | Non Snoop Latency Value | 60 (0x3C) | Min=0; Max=1023; Step=1 | NO |
| PchSetup | 0x459 | w1 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x477 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| PchSetup | 0x497 | w2 | Reserved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| PchSetup | 0x4BF | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PCIE clocks

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0xD9 | w1 | Clock0 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xDA | w1 | Clock1 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xDB | w1 | Clock2 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xDC | w1 | Clock3 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xDD | w1 | Clock4 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xDE | w1 | Clock5 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xDF | w1 | Clock6 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE0 | w1 | Clock7 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE1 | w1 | Clock8 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE2 | w1 | Clock9 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE3 | w1 | Clock10 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE4 | w1 | Clock11 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE5 | w1 | Clock12 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE6 | w1 | Clock13 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE7 | w1 | Clock14 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE8 | w1 | Clock15 assignment | Platform-POR (0) | Platform-POR=0*; Enabled=1; Disabled=2 | NO |
| PchSetup | 0xE9 | w1 | ClkReq for Clock0 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xEA | w1 | ClkReq for Clock1 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xEB | w1 | ClkReq for Clock2 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xEC | w1 | ClkReq for Clock3 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xED | w1 | ClkReq for Clock4 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xEE | w1 | ClkReq for Clock5 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xEF | w1 | ClkReq for Clock6 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF0 | w1 | ClkReq for Clock7 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF1 | w1 | ClkReq for Clock8 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF2 | w1 | ClkReq for Clock9 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF3 | w1 | ClkReq for Clock10 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF4 | w1 | ClkReq for Clock11 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF5 | w1 | ClkReq for Clock12 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF6 | w1 | ClkReq for Clock13 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF7 | w1 | ClkReq for Clock14 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |
| PchSetup | 0xF8 | w1 | ClkReq for Clock15 | Platform-POR (0) | Platform-POR=0*; Disabled=255 | NO |

## Setup → PCIe EQ settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x33A | w1 | PCIe EQ override | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x33B | w1 | PCIe EQ method | PCIe hardware EQ (0) | PCIe hardware EQ=0*; PCIe fixed EQ=1 | NO |
| PchSetup | 0x33C | w1 | PCIe EQ mode | Use presets during EQ (0) | Use presets during EQ=0*; Use coefficients during EQ=1 | NO |
| PchSetup | 0x33D | w1 | Enable EQ phase 2 local transmitter override | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x33E | w1 | EQ PH1 downstream port transmitter preset | 0 (0x0) | Min=0; Max=10; Step=1 | NO |
| PchSetup | 0x33F | w1 | EQ PH1 upstream port transmitter preset | 0 (0x0) | Min=0; Max=10; Step=1 | NO |
| PchSetup | 0x340 | w1 | Number of presets or coefficients used during phase 3 | 0 (0x0) | Min=0; Max=11; Step=1 | NO |
| PchSetup | 0x341 | w1 | Pre-cursor coefficient 0 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x342 | w1 | Pre-cursor coefficient 1 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x343 | w1 | Pre-cursor coefficient 2 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x344 | w1 | Pre-cursor coefficient 3 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x345 | w1 | Pre-cursor coefficient 4 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x346 | w1 | Pre-cursor coefficient 5 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x347 | w1 | Pre-cursor coefficient 6 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x348 | w1 | Pre-cursor coefficient 7 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x349 | w1 | Pre-cursor coefficient 8 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x34A | w1 | Pre-cursor coefficient 9 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x34B | w1 | Post-cursor coefficient 0 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x34C | w1 | Post-cursor coefficient 1 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x34D | w1 | Post-cursor coefficient 2 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x34E | w1 | Post-cursor coefficient 3 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x34F | w1 | Post-cursor coefficient 4 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x350 | w1 | Post-cursor coefficient 5 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x351 | w1 | Post-cursor coefficient 6 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x352 | w1 | Post-cursor coefficient 7 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x353 | w1 | Post-cursor coefficient 8 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x354 | w1 | Post-cursor coefficient 9 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x355 | w1 | Preset 0 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x356 | w1 | Preset 1 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x357 | w1 | Preset 2 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x358 | w1 | Preset 3 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x359 | w1 | Preset 4 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x35A | w1 | Preset 5 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x35B | w1 | Preset 6 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x35C | w1 | Preset 7 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x35D | w1 | Preset 8 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x35E | w1 | Preset 9 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x35F | w1 | Preset 10 | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| PchSetup | 0x360 | w1 | EQ Phase 2 local transmitter override preset | 0 (0x0) | Min=0; Max=10; Step=1 | NO |

## Setup → PEG Port Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x52 | w1 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x53 | w1 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x54 | w1 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x55 | w1 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x56 | w1 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x57 | w1 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x58 | w1 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x59 | w1 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x5A | w1 | Power Down Unused Lanes | Auto (1) | Disabled=0; Auto=1* | NO |
| SaSetup | 0x5B | w1 | Power Down Unused Lanes | Auto (1) | Disabled=0; Auto=1* | NO |
| SaSetup | 0x5C | w1 | Power Down Unused Lanes | Auto (1) | Disabled=0; Auto=1* | NO |
| SaSetup | 0x5D | w1 | Power Down Unused Lanes | Auto (1) | Disabled=0; Auto=1* | NO |
| SaSetup | 0x5E | w1 | PEG0 Max Payload size | Auto (255) | Auto=255*; 128=0; 256 TLP=1 | NO |
| SaSetup | 0x5F | w1 | PEG1 Max Payload size | Auto (255) | Auto=255*; 128=0; 256 TLP=1 | NO |
| SaSetup | 0x60 | w1 | PEG2 Max Payload size | Auto (255) | Auto=255*; 128=0; 256 TLP=1 | NO |
| SaSetup | 0x61 | w1 | PEG3 Max Payload size | Auto (255) | Auto=255*; 128=0; 256 TLP=1 | NO |
| SaSetup | 0x62 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x63 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x64 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x65 | w1 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x66 | w1 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x67 | w1 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x68 | w1 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x69 | w1 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x6A | w1 | Program PCIe ASPM after OpROM | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x6B | w1 | PEG0 Hotplug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x6C | w1 | PEG1 Hotplug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x6D | w1 | PEG2 Hotplug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x6E | w1 | PEG2 Hotplug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x6F | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| SaSetup | 0x70 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| SaSetup | 0x71 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| SaSetup | 0x72 | w1 | Extra Bus Reserved | 0 (0x0) | Min=0; Max=7; Step=1 | NO |
| SaSetup | 0x73 | w2 | Reseved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| SaSetup | 0x75 | w2 | Reseved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| SaSetup | 0x77 | w2 | Reseved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| SaSetup | 0x79 | w2 | Reseved Memory | 10 (0xA) | Min=1; Max=20; Step=1 | NO |
| SaSetup | 0x7B | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0x7C | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0x7D | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |
| SaSetup | 0x7E | w1 | Reserved I/O | 4 (0x4) | Min=4; Max=20; Step=4 | NO |

## Setup → PEG Port Feature Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA27 | w1 | Detect Non-Compliance Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → PEP Constraints Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x32 | w1 | PEP CPU | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x33 | w1 | PEP Graphics | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x34 | w1 | PEP SATA | Adapter D3 (3) | No Constraint=0; Adapter D0/F1=1; Raid Volume0=2; Adapter D3=3* | NO |
| Setup | 0x35 | w1 | PEP UART | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x36 | w1 | PEP I2C0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x37 | w1 | PEP I2C1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x38 | w1 | PEP I2C2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x39 | w1 | PEP I2C3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x3A | w1 | PEP I2C4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x3B | w1 | PEP I2C5 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x3C | w1 | PEP SPI | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x3D | w1 | PEP XHCI | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x3E | w1 | PEP Audio | D0/F1 (1) | No Constraint=0; D0/F1=1*; D3=3 | NO |
| Setup | 0x41 | w1 | PEP IPU | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x42 | w1 | PEP GNA | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x43 | w1 | PEP CSME | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x44 | w1 | PEP LAN(GBE) | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x45 | w1 | PEP THC0 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x46 | w1 | PEP THC1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x47 | w1 | PEP TCSS | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x79A | w1 | PEP PCIe Storage | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x8D4 | w1 | PEP VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x956 | w1 | PEP PCIe PEG0/DG | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x95D | w1 | PEP PEG STORAGE | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x95E | w1 | PEP HECI3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x98C | w1 | PEP PCIe PEG1/DG2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → Pch Thermal Throttling Control

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x65F | w1 | Thermal Throttling Level | Suggested Setting (1) | Suggested Setting=1*; Manual=0 | NO |
| PchSetup | 0x660 | w2 | T0 Level | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x662 | w2 | T1 Level | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x664 | w2 | T2 Level | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x666 | w1 | Thermal Throttling | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x667 | w1 | TT State 13 | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x668 | w1 | Thermal Throttling Lock | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x669 | w1 | DMI Thermal Setting | Suggested Setting (1) | Suggested Setting=1*; Manual=0 | NO |
| PchSetup | 0x66A | w1 | Thermal Sensor 0 Width | x8 (3) | x1=0; x2=1; x4=2; x8=3*; x16=4 | NO |
| PchSetup | 0x66B | w1 | Thermal Sensor 1 Width | x4 (2) | x1=0; x2=1; x4=2*; x8=3; x16=4 | NO |
| PchSetup | 0x66C | w1 | Thermal Sensor 2 Width | x2 (1) | x1=0; x2=1*; x4=2; x8=3; x16=4 | NO |
| PchSetup | 0x66D | w1 | Thermal Sensor 3 Width | x1 (0) | x1=0*; x2=1; x4=2; x8=3; x16=4 | NO |
| PchSetup | 0x66E | w1 | DMI Thermal Sensor Autonomous Width | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x66F | w1 | SATA Thermal Setting | Suggested Setting (1) | Suggested Setting=1*; Manual=0 | NO |
| PchSetup | 0x670 | w1 | T1 Multipler | x1 (1) | Disabled=0; x1=1*; x2=2; x4=3 | NO |
| PchSetup | 0x671 | w1 | T2 Multipler | x2 (2) | Disabled=0; x1=1; x2=2*; x4=3 | NO |
| PchSetup | 0x672 | w1 | T3 Multipler | x4 (3) | Disabled=0; x1=1; x2=2; x4=3* | NO |
| PchSetup | 0x673 | w1 | Tdispatch | ~32us (0) | ~32us=0*; ~128us=1; ~8us=3; ~32ms=0; ~128ms=1; ~8ms=3 | NO |
| PchSetup | 0x674 | w1 | Tinactive | ~32us (0) | ~32us=0*; ~128us=1; ~8us=3; ~32ms=0; ~128ms=1; ~8ms=3 | NO |
| PchSetup | 0x675 | w1 | Alternate Fast Init Tdispatch | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x676 | w1 | T1 Multipler | x1 (1) | Disabled=0; x1=1*; x2=2; x4=3 | NO |
| PchSetup | 0x677 | w1 | T2 Multipler | x2 (2) | Disabled=0; x1=1; x2=2*; x4=3 | NO |
| PchSetup | 0x678 | w1 | T3 Multipler | x4 (3) | Disabled=0; x1=1; x2=2; x4=3* | NO |
| PchSetup | 0x679 | w1 | Tdispatch | ~32us (0) | ~32us=0*; ~128us=1; ~8us=3; ~32ms=0; ~128ms=1; ~8ms=3 | NO |
| PchSetup | 0x67A | w1 | Tinactive | ~32us (0) | ~32us=0*; ~128us=1; ~8us=3; ~32ms=0; ~128ms=1; ~8ms=3 | NO |
| PchSetup | 0x67B | w1 | Alternate Fast Init Tdispatch | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → Platform Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x25 | w1 | Firmware Configuration | Test (2) | Ignore Policy Update=0; Production=1; Test=2* | NO |
| Setup | 0x5E5 | w1 | PS2 Keyboard and Mouse | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| Setup | 0x5F3 | w1 | Pmic Vcc IO Level | Disable (7) | Disable=7*; 1.05V=0; 1.071V=1; 1.023V=2; 0.997V=3; 0.850V=4; 0.900V=5; 0.950V=6 | NO |
| Setup | 0x5F4 | w1 | Pmic Vddq Level | Disable (8) | Disable=8*; 0=0; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6; 7=7 | NO |
| Setup | 0x654 | w1 | Power Sharing Manager | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x655 | w1 | Domain Type SPLC 1 | 9 (0x9) | Min=1; Max=50; Step=1 | NO |
| Setup | 0x656 | w4 | Default Power Limit 1 SPLC | 4000 (0xFA0) | Min=1; Max=10000; Step=1 | NO |
| Setup | 0x65A | w4 | Default Time Window 1 SPLC | 30000 (0x7530) | Min=1; Max=100000; Step=1 | NO |
| Setup | 0x65E | w1 | Domain Type DPLC 1 | 9 (0x9) | Min=1; Max=50; Step=1 | NO |
| Setup | 0x65F | w1 | Domain Preference DPLC 1 | 9 (0x9) | Min=1; Max=50; Step=1 | NO |
| Setup | 0x660 | w2 | Power Limit Index 1 DPLC | 0 (0x0) | Min=0; Max=10; Step=1 | NO |
| Setup | 0x662 | w2 | Default Power Limit 1 DPLC | 1200 (0x4B0) | Min=1; Max=10000; Step=1 | NO |
| Setup | 0x664 | w4 | Default Time Window 1 DPLC | 30000 (0x7530) | Min=1; Max=100000; Step=1 | NO |
| Setup | 0x668 | w2 | Minimum Power Limit 1 DPLC | 1200 (0x4B0) | Min=1; Max=10000; Step=1 | NO |
| Setup | 0x66A | w2 | Maximum Power Limit 1 DPLC | 1200 (0x4B0) | Min=1; Max=10000; Step=1 | NO |
| Setup | 0x66C | w2 | Maximum Time Window 1 DPLC | 1000 (0x3E8) | Min=1; Max=10000; Step=1 | NO |
| Setup | 0x6CB | w1 | Enable FFU Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x74F | w1 | HID Event Filter Driver | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x750 | w1 | Pmic SlpS0 VM Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x752 | w4 | HEBC value | 144371 (0x233F3) | Min=0; Max=4294967295; Step=1 | NO |
| Setup | 0x756 | w1 | Delay to wait for WWAN device to be ready before SAR reset. | 8 (0x8) | Min=0; Max=255; Step=1 | NO |
| Setup | 0x78A | w1 | Charging Method | Normal Charging (0) | Normal Charging=0*; Fast Charging=1 | NO |
| Setup | 0x78D | w1 | System Time and Alarm Source | Legacy RTC (1) | ACPI Time and Alarm Device=0; Legacy RTC=1* | NO |
| Setup | 0x78E | w1 | Intel Trusted Device Setup Boot | Disabled (0) | Enabled=1; Disabled=0* | NO |
| Setup | 0x796 | w1 | Enable xdpclock | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x7A4 | w1 | Enable PowerMeter | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x8D2 | w1 | Device password support | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x8F8 | w1 | Enable Pcie X1 Slot2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x902 | w1 | DGPU Power Enable | Disabled (0) | Enabled=1; Disabled=0* | NO |
| Setup | 0x906 | w1 | DG1 Platform Support | Add In Card (0) | Add In Card=0*; MB Down=1 | NO |
| Setup | 0x97F | w1 | Power Loss Notification Feature | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x98D | w1 | DG2 Platform Support | Add In Card (0) | Add In Card=0*; MB Down=1 | NO |

## Setup → Platform Thermal Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x5E7 | w1 | Active Trip Point 1 | 55 C (55) | Disabled=127; 15 C=15; 23 C=23; 31 C=31; 39 C=39; 47 C=47; 55 C=55*; 63 C=63; 71 C=71; 79 C=79; 87 C=87; 95 C=95; 103 C=103; 111 C=111; 119 C (POR)=119 | NO |
| Setup | 0x5E8 | w1 | Active Trip Point 0 | 71 C (71) | Disabled=127; 15 C=15; 23 C=23; 31 C=31; 39 C=39; 47 C=47; 55 C=55; 63 C=63; 71 C=71*; 79 C=79; 87 C=87; 95 C=95; 103 C=103; 111 C=111; 119 C (POR)=119 | NO |
| Setup | 0x5E9 | w1 | Active Trip Point 1 Fan Speed | 75 (0x4B) | Min=0; Max=100; Step=1 | NO |
| Setup | 0x5EA | w1 | Active Trip Point 0 Fan Speed | 100 (0x64) | Min=0; Max=100; Step=1 | NO |
| Setup | 0x5EB | w1 | Passive Trip Point | 95 C (95) | Disabled=127; 15 C=15; 23 C=23; 31 C=31; 39 C=39; 47 C=47; 55 C=55; 63 C=63; 71 C=71; 79 C=79; 87 C=87; 95 C=95; 103 C=103; 111 C=111; 119 C (POR)=119 | NO |
| Setup | 0x5EC | w1 | Critical Trip Point | 119 C (POR) (119) | 15 C=15; 23 C=23; 31 C=31; 39 C=39; 47 C=47; 55 C=55; 63 C=63; 71 C=71; 79 C=79; 87 C=87; 95 C=95; 100 C=100; 103 C=103; 111 C=111; 119 C (POR)=119; 127 C=127; 130 C=130 | NO |
| Setup | 0x5ED | w1 | Passive TC1 Value | 1 (0x1) | Min=1; Max=16; Step=1 | NO |
| Setup | 0x5EE | w1 | Passive TC2 Value | 5 (0x5) | Min=1; Max=16; Step=1 | NO |
| Setup | 0x5EF | w1 | Passive TSP Value | 10 (0xA) | Min=2; Max=32; Step=2 | NO |
| Setup | 0x5F0 | w1 | Active Trip Points | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x5F1 | w1 | Passive Trip Points | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x5F2 | w1 | Critical Trip Points | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x5F6 | w1 | CPU Temp Read | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x5F7 | w1 | CPU Energy Read | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x5F8 | w1 | PCH Temp Read | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x5F9 | w1 | Alert Enable Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x5FA | w1 | PCH Alert | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x5FB | w1 | DIMM Alert | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x5FC | w1 | CPU Temp | 72 (0x48) | Min=1; Max=110; Step=1 | NO |
| Setup | 0x5FD | w1 | CPU Fan Speed | 65 (0x41) | Min=1; Max=100; Step=1 | NO |

## Setup → Power & Performance

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x172 | w1 | Intel(R) Speed Shift Technology Interrupt Control | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Processor

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x137 | w1 | Core Max OC Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x138 | w1 | Core Voltage Mode | Adaptive (0) | Adaptive=0*; Override=1 | NO |
| CpuSetup | 0x139 | w2 | Core Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| CpuSetup | 0x13B | w2 | Core Voltage Offset | 50 (0x32) | Min=0; Max=1000; Step=1 | SI |
| CpuSetup | 0x13D | w1 | Offset Prefix | - (1) | +=0*; -=1 | SI |
| CpuSetup | 0x13E | w2 | Core Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| CpuSetup | 0x140 | w1 | AVX2 Ratio Offset | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| CpuSetup | 0x141 | w1 | AVX512 Ratio Offset | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| CpuSetup | 0x166 | w1 | TjMax Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| CpuSetup | 0x195 | w1 | AVX2 Voltage Guardband Scale Factor | 0 (0x0) | Min=0; Max=200; Step=1 | NO |
| CpuSetup | 0x196 | w1 | AVX512 Voltage Guardband Scale Factor | 0 (0x0) | Min=0; Max=200; Step=1 | NO |
| CpuSetup | 0x19F | w1 | VF Point Offset Mode | Legacy (0) | Legacy=0*; Selection=1 | NO |
| CpuSetup | 0x1A1 | w2 | VF Point 1 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1A3 | w2 | VF Point 2 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1A5 | w2 | VF Point 3 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1A7 | w2 | VF Point 4 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1A9 | w2 | VF Point 5 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1AB | w2 | VF Point 6 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1AD | w2 | VF Point 7 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1AF | w2 | VF Point 8 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1B1 | w2 | VF Point 9 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1B3 | w2 | VF Point 10 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1B5 | w2 | VF Point 11 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1B7 | w2 | VF Point 12 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1B9 | w2 | VF Point 13 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1BB | w2 | VF Point 14 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1BD | w2 | VF Point 15 Offset | 0 (0x0) | Min=0; Max=1000; Step=1 | NO |
| CpuSetup | 0x1BF | w1 | VF Point 1 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C0 | w1 | VF Point 2 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C1 | w1 | VF Point 3 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C2 | w1 | VF Point 4 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C3 | w1 | VF Point 5 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C4 | w1 | VF Point 6 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C5 | w1 | VF Point 7 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C6 | w1 | VF Point 8 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C7 | w1 | VF Point 9 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C8 | w1 | VF Point 10 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1C9 | w1 | VF Point 11 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1CA | w1 | VF Point 12 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1CB | w1 | VF Point 13 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1CC | w1 | VF Point 14 Offset Prefix | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x1CD | w1 | (sin nombre) | + (0) | +=0*; -=1 | NO |
| CpuSetup | 0x21E | w1 | Per Core Ratio Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x21F | w1 | Core 0 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x220 | w1 | Core 1 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x221 | w1 | Core 2 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x222 | w1 | Core 3 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x223 | w1 | Core 4 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x224 | w1 | Core 5 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x225 | w1 | Core 6 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |
| CpuSetup | 0x226 | w1 | Core 7 Max Ratio | 0 (0x0) | Min=0; Max=120; Step=1 | NO |

## Setup → RC ACPI Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| AmiWrapperSetup | 0x0 | w1 | HW Notification | Enabled (1) | Disabled=0; Enabled=1* | NO |
| AmiWrapperSetup | 0x1 | w1 | Intel RMT State | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x1 | w1 | BDAT ACPI Table Support | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x26 | w1 | Native PCIE Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x27 | w1 | Native ASPM | Auto (2) | Auto=2*; Enabled=1; Disabled=0 | NO |
| Setup | 0x28 | w1 | PTID Support | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x29 | w1 | ACPI Debug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x2E | w1 | PCI Delay Optimization | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x2F | w1 | Wake System from S5 via RTC | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x30 | w1 | PECI Access Method | Direct I/O (0) | Direct I/O=0*; ACPI=1 | NO |
| Setup | 0x31 | w1 | Low Power S0 Idle Capability | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x48 | w1 | EC Notification | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x49 | w1 | EC CS Debug Light | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x4A | w1 | EC Low Power Mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x4D | w1 | Sensor Standby | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x4E | w1 | CS PL1 Limit | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x4F | w2 | CS PL1 Value | 4500 (0x1194) | Min=3000; Max=20000; Step=125 | NO |
| Setup | 0x53 | w1 | LPIT Residency Counter | C10 (1) | C10=1*; SLP S0=3; ATX Shutdown (PS_ON)=7 | NO |
| Setup | 0x54 | w1 | Intel Ready Mode Technology | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x6E0 | w1 | MSI enabled | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Ring

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x142 | w1 | Ring Max OC Ratio | 0 (0x0) | Min=0; Max=85; Step=1 | NO |
| CpuSetup | 0x143 | w1 | Ring Down Bin | Enabled (1) | Disabled=0; Enabled=1* | NO |
| CpuSetup | 0x144 | w1 | Ring Voltage Mode | Adaptive (0) | Adaptive=0*; Override=1 | NO |
| CpuSetup | 0x145 | w2 | Ring Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| CpuSetup | 0x147 | w2 | Ring Voltage Offset | 50 (0x32) | Min=0; Max=1000; Step=1 | SI |
| CpuSetup | 0x149 | w1 | Offset Prefix | - (1) | +=0*; -=1 | SI |
| CpuSetup | 0x14A | w2 | Ring Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| CpuSetup | 0x17A | w1 | Min Ring Ratio Limit | 0 (0x0) | Min=0; Max=85; Step=1 | NO |
| CpuSetup | 0x17C | w1 | Max Ring Ratio Limit | 0 (0x0) | Min=0; Max=85; Step=1 | NO |

## Setup → SA TCSS USB Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0xC8 | w1 | TCSS xDCI Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xCC | w1 | USB CONNECT OVERRIDE | Disabled (0) | Disabled=0*; Enabled=1* | NO |

## Setup → SATA And RST Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x48 | w1 | SATA Controller(s) | Enabled (1) | Enabled=1; Disabled=0 | NO |
| PchSetup | 0x49 | w1 | SATA Mode Selection | AHCI (0) | AHCI=0*; RAID=1 | NO |
| PchSetup | 0x4A | w1 | Sata Interrupt Selection | Msix (0) | Msix=0*; Msi=1; Legacy=2 | NO |
| PchSetup | 0x4B | w1 | Port 0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4C | w1 | Port 1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4D | w1 | Port 2 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4E | w1 | Port 3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x4F | w1 | Port 4 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x50 | w1 | Port 5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x51 | w1 | Port 6 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x52 | w1 | Port 7 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x53 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x54 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x55 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x56 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x57 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x58 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x59 | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x5A | w1 | Hot Plug | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x5B | w1 | Mechanical Presence Switch | Disabled (0) | Disabled=0; Enabled=1* | SI |
| PchSetup | 0x5C | w1 | Mechanical Presence Switch | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x5D | w1 | Mechanical Presence Switch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x5E | w1 | Mechanical Presence Switch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x5F | w1 | Mechanical Presence Switch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x60 | w1 | Mechanical Presence Switch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x61 | w1 | Mechanical Presence Switch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x62 | w1 | Mechanical Presence Switch | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x63 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x64 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x65 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x66 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x67 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x68 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x69 | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6A | w1 | Spin Up Device | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6B | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6C | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6D | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6E | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x6F | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x70 | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x71 | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x72 | w1 | External | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x73 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x74 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x75 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x76 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x77 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x78 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x79 | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x7A | w1 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x7B | w1 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7C | w1 | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7D | w1 | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7E | w1 | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7F | w1 | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x80 | w1 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x81 | w1 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x82 | w1 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x92 | w1 | RAID Device ID | Client (0) | Client=0*; Alternate=1; Server=2 | NO |
| PchSetup | 0x93 | w1 | Aggressive LPM Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x94 | w1 | SATA Test Mode | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0x95 | w1 | SATA Port 0 DevSlp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x96 | w1 | SATA Port 1 DevSlp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x97 | w1 | SATA Port 2 DevSlp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x98 | w1 | SATA Port 3 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x99 | w1 | SATA Port 4 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9A | w1 | SATA Port 5 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9B | w1 | SATA Port 6 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9C | w1 | SATA Port 7 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9D | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9E | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9F | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA0 | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA1 | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA2 | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA3 | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA4 | w1 | DITO Configuration | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xA5 | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xA7 | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xA9 | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xAB | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xAD | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xAF | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xB1 | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xB3 | w2 | DITO Value | 625 (0x271) | Min=0; Max=1023; Step=0 | NO |
| PchSetup | 0xB5 | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xB6 | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xB7 | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xB8 | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xB9 | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xBA | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xBB | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xBC | w1 | DM Value | 15 (0xF) | Min=0; Max=15; Step=0 | NO |
| PchSetup | 0xBD | w1 | PCIe Storage Dev On Port 1 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xBE | w1 | PCIe Storage Dev On Port 2 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xBF | w1 | PCIe Storage Dev On Port 3 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC0 | w1 | PCIe Storage Dev On Port 4 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC1 | w1 | PCIe Storage Dev On Port 5 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC2 | w1 | PCIe Storage Dev On Port 6 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC3 | w1 | PCIe Storage Dev On Port 7 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC4 | w1 | PCIe Storage Dev On Port 8 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC5 | w1 | PCIe Storage Dev On Port 9 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC6 | w1 | PCIe Storage Dev On Port 10 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC7 | w1 | PCIe Storage Dev On Port 11 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC8 | w1 | PCIe Storage Dev On Port 12 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC9 | w1 | PCIe Storage Dev On Port 13 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCA | w1 | PCIe Storage Dev On Port 14 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCB | w1 | PCIe Storage Dev On Port 15 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCC | w1 | PCIe Storage Dev On Port 16 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCD | w1 | PCIe Storage Dev On Port 17 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCE | w1 | PCIe Storage Dev On Port 18 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCF | w1 | PCIe Storage Dev On Port 19 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD0 | w1 | PCIe Storage Dev On Port 20 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD1 | w1 | PCIe Storage Dev On Port 21 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD2 | w1 | PCIe Storage Dev On Port 22 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD3 | w1 | PCIe Storage Dev On Port 23 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD4 | w1 | PCIe Storage Dev On Port 24 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |

## Setup → SDIO Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SdioDevConfiguration | 0x0 | w1 | SDIO Access Mode | Auto (0) | Auto=0*; ADMA=1; SDMA=2; PIO=3 | NO |
| SdioDevConfiguration | 0xA | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x13 | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x1C | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x25 | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x2E | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x37 | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x40 | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |
| SdioDevConfiguration | 0x49 | w1 | (sin nombre) | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3 | NO |

## Setup → SIO Common Setting

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SioSetupData | 0x0 | w1 | Lock Legacy Resources | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → SMART Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA0E | w1 | SMART Self Test | Enabled (1) | Disabled=0; Enabled=1 | NO |

## Setup → Scheduled Power-On

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| ALCSetup | 0xA | w1 | Sunday | Disabled (0) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0xB | w1 | Monday | Disabled (0) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0xC | w1 | Tuesday | Disabled (0) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0xD | w1 | Wednesday | Disabled (0) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0xE | w1 | Thursday | Disabled (0) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0xF | w1 | Friday | Disabled (0) | Disabled=0; Enabled=1* | NO |
| ALCSetup | 0x10 | w1 | Saturday | Disabled (0) | Disabled=0; Enabled=1* | NO |

## Setup → Secure Boot

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SecureBootSetup | 0x0 | w1 | Secure Boot | Disabled (0) | Disabled=0; Enabled=1* | NO |
| SecureBootSetup | 0x1 | w1 | Secure Boot Mode | Custom (1) | Standard=0*; Custom=1 | NO |

## Setup → Secure Erase Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x74D | w1 | Secure Erase mode | Simulated (0) | Simulated=0*; Real=1 | NO |
| Setup | 0x74E | w1 | Force Secure Erase | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → Security

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| AMITSESetup | 0x0 | w32 | User Password | <vacía> | MinSize=4; MaxSize=16 | NO |
| AMITSESetup | 0x0 | w32 | Power-On Password | <vacía> | MinSize=0; MaxSize=16 | NO |
| AMITSESetup | 0x20 | w32 | Administrator Password | <vacía> | MinSize=4; MaxSize=16 | NO |
| AMITSESetup | 0x20 | w32 | Administrator Password | <vacía> | MinSize=0; MaxSize=16 | NO |
| Setup | 0xA3A | w1 | TPM Device | Available (1) | Available=1*; Hidden=0 | NO |
| Setup | 0xA3B | w1 | TPM State | Enabled (2) | Disabled=1*; Enabled=2 | SI |
| Setup | 0xA3C | w1 | Clear TPM | No (0) | No=0*; Yes=1 | NO |

## Setup → Security Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x1B | w1 | RTC Memory Lock | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x1C | w1 | BIOS Lock | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x1D | w1 | Force unlock on all GPIO pads | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → Serial IO Finger Print Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x51B | w1 | Finger Print Sensor | Disabled (0) | Disabled=0; FPC1011=1; FPC1020=2; VFSI6101=3; Synaptics VFSI7500=4; EGIS0300=5; FPC1021=6 | NO |
| Setup | 0x51C | w1 | Finger Print Interrupt Mode | APIC Interrupt (1) | GPIO Interrupt=0; APIC Interrupt=1* | NO |
| Setup | 0x5D1 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5D3 | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5D5 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5D7 | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO I2C0 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x500 | w1 | Connected device | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x525 | w2 | StandardSpeed SCL High | 409 (0x199) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x527 | w2 | StandardSpeed SCL Low | 576 (0x240) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x529 | w2 | StandardSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x52B | w2 | FastSpeed SCL High | 63 (0x3F) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x52D | w2 | FastSpeed SCL Low | 179 (0xB3) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x52F | w2 | FastSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x531 | w2 | FastSpeedPlus SCL High | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x533 | w2 | FastSpeedPlus SCL Low | 65 (0x41) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x535 | w2 | FastSpeedPlus SDA Hold | 20 (0x14) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x537 | w2 | HighSpeed SCL High | 11 (0xB) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x539 | w2 | HighSpeed SCL Low | 22 (0x16) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x53B | w2 | HighSpeed SDA Hold | 5 (0x5) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5B5 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5B7 | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO I2C1 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x501 | w1 | Connected device | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x53D | w2 | StandardSpeed SCL High | 409 (0x199) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x53F | w2 | StandardSpeed SCL Low | 576 (0x240) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x541 | w2 | StandardSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x543 | w2 | FastSpeed SCL High | 63 (0x3F) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x545 | w2 | FastSpeed SCL Low | 179 (0xB3) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x547 | w2 | FastSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x549 | w2 | FastSpeedPlus SCL High | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x54B | w2 | FastSpeedPlus SCL Low | 65 (0x41) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x54D | w2 | FastSpeedPlus SDA Hold | 20 (0x14) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x54F | w2 | HighSpeed SCL High | 11 (0xB) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x551 | w2 | HighSpeed SCL Low | 22 (0x16) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x553 | w2 | HighSpeed SDA Hold | 5 (0x5) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5B9 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5BB | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO I2C2 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x502 | w1 | Connected device | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x555 | w2 | StandardSpeed SCL High | 409 (0x199) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x557 | w2 | StandardSpeed SCL Low | 576 (0x240) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x559 | w2 | StandardSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x55B | w2 | FastSpeed SCL High | 63 (0x3F) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x55D | w2 | FastSpeed SCL Low | 179 (0xB3) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x55F | w2 | FastSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x561 | w2 | FastSpeedPlus SCL High | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x563 | w2 | FastSpeedPlus SCL Low | 65 (0x41) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x565 | w2 | FastSpeedPlus SDA Hold | 20 (0x14) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x567 | w2 | HighSpeed SCL High | 11 (0xB) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x569 | w2 | HighSpeed SCL Low | 22 (0x16) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x56B | w2 | HighSpeed SDA Hold | 5 (0x5) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5BD | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5BF | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO I2C3 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x503 | w1 | Connected device | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x56D | w2 | StandardSpeed SCL High | 409 (0x199) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x56F | w2 | StandardSpeed SCL Low | 576 (0x240) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x571 | w2 | StandardSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x573 | w2 | FastSpeed SCL High | 63 (0x3F) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x575 | w2 | FastSpeed SCL Low | 179 (0xB3) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x577 | w2 | FastSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x579 | w2 | FastSpeedPlus SCL High | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x57B | w2 | FastSpeedPlus SCL Low | 65 (0x41) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x57D | w2 | FastSpeedPlus SDA Hold | 20 (0x14) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x57F | w2 | HighSpeed SCL High | 11 (0xB) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x581 | w2 | HighSpeed SCL Low | 22 (0x16) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x583 | w2 | HighSpeed SDA Hold | 5 (0x5) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5C1 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5C3 | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO I2C4 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x585 | w2 | StandardSpeed SCL High | 409 (0x199) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x587 | w2 | StandardSpeed SCL Low | 576 (0x240) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x589 | w2 | StandardSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x58B | w2 | FastSpeed SCL High | 63 (0x3F) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x58D | w2 | FastSpeed SCL Low | 179 (0xB3) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x58F | w2 | FastSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x591 | w2 | FastSpeedPlus SCL High | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x593 | w2 | FastSpeedPlus SCL Low | 65 (0x41) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x595 | w2 | FastSpeedPlus SDA Hold | 20 (0x14) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x597 | w2 | HighSpeed SCL High | 11 (0xB) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x599 | w2 | HighSpeed SCL Low | 22 (0x16) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x59B | w2 | HighSpeed SDA Hold | 5 (0x5) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5C5 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5C7 | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO I2C5 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x59D | w2 | StandardSpeed SCL High | 409 (0x199) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x59F | w2 | StandardSpeed SCL Low | 576 (0x240) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5A1 | w2 | StandardSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5A3 | w2 | FastSpeed SCL High | 63 (0x3F) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5A5 | w2 | FastSpeed SCL Low | 179 (0xB3) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5A7 | w2 | FastSpeed SDA Hold | 16 (0x10) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5A9 | w2 | FastSpeedPlus SCL High | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5AB | w2 | FastSpeedPlus SCL Low | 65 (0x41) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5AD | w2 | FastSpeedPlus SDA Hold | 20 (0x14) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5AF | w2 | HighSpeed SCL High | 11 (0xB) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5B1 | w2 | HighSpeed SCL Low | 22 (0x16) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5B3 | w2 | HighSpeed SDA Hold | 5 (0x5) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x5C9 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5CB | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO SPI0 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x61A | w1 | ChipSelect 0 polarity | Active High (1) | Active Low=0; Active High=1* | NO |
| PchSetup | 0x61B | w1 | ChipSelect 1 polarity | Active High (1) | Active Low=0; Active High=1* | NO |
| Setup | 0x5CD | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5CF | w2 | D0->D3 idle timeout (screen on) | 2000 (0x7D0) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO SPI1 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x61C | w1 | ChipSelect 0 polarity | Active High (1) | Active Low=0; Active High=1* | NO |
| PchSetup | 0x61D | w1 | ChipSelect 1 polarity | Active High (1) | Active Low=0; Active High=1* | NO |
| Setup | 0x515 | w1 | Connected device | 0 (0x0) | Min=0; Max=255; Step=0 | NO |

## Setup → Serial IO SPI2 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x61E | w1 | ChipSelect 0 polarity | Active High (1) | Active Low=0; Active High=1* | NO |
| PchSetup | 0x61F | w1 | ChipSelect 1 polarity | Active High (1) | Active Low=0; Active High=1* | NO |
| Setup | 0x516 | w1 | Connected device | 0 (0x0) | Min=0; Max=255; Step=0 | NO |

## Setup → Serial IO Touch Pad Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x508 | w1 | Touch Pad | Synaptics Precision Touchpad (1) | Disabled=0; Synaptics Precision Touchpad=1*; Synaptics Forcepad=2; ALPS Precision Touchpad ClickPad=6; GCS Touchpad=7; Custom device=5 | NO |
| Setup | 0x509 | w1 | Touch Pad Interrupt Mode | GPIO Interrupt (0) | GPIO Interrupt=0*; APIC Interrupt=1 | NO |
| Setup | 0x50A | w1 | Device's bus address | 0 (0x0) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x50B | w2 | Device's HID address | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| Setup | 0x50D | w1 | Device's bus speed | 100kHz (0) | 100kHz=0*; 400kHz=1; 1MHz=2 | NO |

## Setup → Serial IO Touch Panel Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x50E | w1 | Touch Panel | Elan2097 TouchPanel (3) | Disabled=0; Atmel3432 TouchPanel=1; Atmel2952 TouchPanel=2; Elan2097 TouchPanel=3*; N-Trig/Samsung 13.3"=4; WACOM TouchPanel=6; Custom device=7 | NO |
| Setup | 0x50F | w1 | Touch Panel Interrupt Mode | GPIO Interrupt (0) | GPIO Interrupt=0*; APIC Interrupt=1 | NO |
| Setup | 0x510 | w1 | Device's bus address | 0 (0x0) | Min=0; Max=127; Step=1 | NO |
| Setup | 0x511 | w2 | Device's HID address | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| Setup | 0x513 | w1 | Device's bus speed | 400kHz (1) | 100kHz=0; 400kHz=1*; 1MHz=2 | NO |

## Setup → Serial IO UART0 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x638 | w1 | DMA Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x63F | w1 | Hardware Flow Control | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x646 | w1 | Power Gating | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| Setup | 0x5D9 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5DB | w2 | D0->D3 idle timeout (screen on) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO UART1 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x639 | w1 | DMA Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x640 | w1 | Hardware Flow Control | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x647 | w1 | Power Gating | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| Setup | 0x5DD | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5DF | w2 | D0->D3 idle timeout (screen on) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial IO UART2 Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x63A | w1 | DMA Enable | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x641 | w1 | Hardware Flow Control | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x648 | w1 | Power Gating | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| Setup | 0x5E1 | w2 | D0->D3 idle timeout (screen off) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |
| Setup | 0x5E3 | w2 | D0->D3 idle timeout (screen on) | 200 (0xC8) | Min=1; Max=10000; Step=0 | NO |

## Setup → Serial Port Console Redirection

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA14 | w1 | Console Redirection | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0xA1C | w1 | Console Redirection EMS | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → SerialIo Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x628 | w1 | SPI0 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x629 | w1 | SPI1 Controller | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x62A | w1 | SPI2 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x62B | w1 | SPI3 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x62C | w1 | SPI4 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x62D | w1 | SPI5 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x62E | w1 | SPI6 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x631 | w1 | UART0 Controller | Disabled (0) | Disabled=0*; Enabled=1; Communication port (COM)=3 | NO |
| PchSetup | 0x632 | w1 | UART1 Controller | Disabled (0) | Disabled=0*; Enabled=1; Communication port (COM)=3 | NO |
| PchSetup | 0x633 | w1 | UART2 Controller | Disabled (0) | Disabled=0*; Communication port (COM)=3; Enabled=1 | NO |
| PchSetup | 0x634 | w1 | UART3 Controller | Disabled (0) | Disabled=0*; Enabled=1; Communication port (COM)=3 | NO |
| PchSetup | 0x635 | w1 | UART4 Controller | Disabled (0) | Disabled=0*; Enabled=1; Communication port (COM)=3 | NO |
| PchSetup | 0x636 | w1 | UART5 Controller | Disabled (0) | Disabled=0*; Enabled=1; Communication port (COM)=3 | NO |
| PchSetup | 0x637 | w1 | UART6 Controller | Disabled (0) | Disabled=0*; Enabled=1; Communication port (COM)=3 | NO |
| PchSetup | 0x64D | w1 | I2C0 Controller | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x64E | w1 | I2C1 Controller | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x64F | w1 | I2C2 Controller | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x650 | w1 | I2C3 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x651 | w1 | I2C4 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x652 | w1 | I2C5 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x653 | w1 | I2C6 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x654 | w1 | I2C7 Controller | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x657 | w1 | GPIO IRQ Route | IRQ14 (14) | IRQ14=14*; IRQ15=15 | NO |
| PchSetup | 0x65B | w1 | Additional Serial IO devices | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x51F | w1 | WITT/MITT Test Device | Disabled (0) | Disabled=0*; Enabled - I2C0=1; Enabled - I2C1=2; Enabled - I2C2=3; Enabled - I2C3=4; Enabled - I2C4=5; Enabled - I2C5=6; Enabled - SPI0=7; Enabled - SPI1=8; Enabled - SPI2=9 | NO |
| Setup | 0x520 | w1 | WITT/MITT Device selection | MITT (1) | WITT=0; MITT=1* | NO |
| Setup | 0x521 | w1 | UART Test Device | Disabled (0) | Disabled=0*; Enabled - UART0=1; Enabled - UART1=2; Enabled - UART2=3 | NO |
| Setup | 0x524 | w1 | SerialIO timing parameters | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Setup → Software Feature Mask Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x83 | w1 | RAID0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x84 | w1 | RAID1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x85 | w1 | RAID10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x86 | w1 | RAID5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x87 | w1 | Intel Rapid Recovery Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x88 | w1 | OROM UI and BANNER | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x89 | w1 | HDD Unlock | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x8A | w1 | LED Locate | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x8B | w1 | IRRT Only on eSATA | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x8C | w1 | Smart Response Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x8D | w1 | OROM UI Normal Delay | 2 secs (0) | 2 secs=0*; 4 secs=1; 6 secs=2; 8 secs=3 | NO |
| PchSetup | 0x8E | w1 | RST Force Form | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x90 | w1 | System Acceleration with Intel(R) Optane(TM) Memory | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x91 | w1 | CPU Attached Storage | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Switchable Graphics

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0xA29 | w1 | SG Mode Select | Muxless (2) | Muxless=2* | NO |

## Setup → System Agent (SA) Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x86 | w1 | Thermal Device (B0:D4:F0) | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x87 | w1 | VT-d | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x88 | w1 | Above 4GB MMIO BIOS assignment | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x89 | w1 | GNA Device (B0:D8:F0) | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x8A | w1 | IPU Device (B0:D5:F0) | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x8B | w1 | IPU IMR Configuration | IPU Camera (0) | IPU Camera=0*; IPU Gen=1 | NO |
| SaSetup | 0x8C | w1 | eDRAM Mode | eDRAM HW Mode (2) | SW Mode eDRAM Off=0; SW Mode eDRAM On=1; eDRAM HW Mode=2* | NO |
| SaSetup | 0x91 | w1 | X2APIC Opt Out | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x92 | w1 | DMA Control Guarantee | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0xB8 | w1 | Stop Grant Configuration | Auto (1) | Auto=1*; Manual=0 | NO |
| SaSetup | 0xB9 | w1 | Number of Stop Grant Cycles | 1 (0x1) | Min=1; Max=63; Step=0 | NO |
| SaSetup | 0xFF | w1 | Cpu CrashLog (Device 10) | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x1DE | w1 | CRID Support | Disabled (0) | Enabled=1; Disabled=0* | NO |
| SaSetup | 0x213 | w1 | WRC Feature | Disabled (0) | Enabled=1; Disabled=0* | NO |

## Setup → TCSS Platform Setting

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x410 | w1 | Dp-In Connection Policy | Internal Only (0) | Internal Only=0*; External First=1 | NO |
| SaSetup | 0x42A | w1 | Dynamic one-time switch | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x42B | w2 | Delay before sending command | 0 (0x0) | Min=0; Max=5000; Step=1 | NO |
| SaSetup | 0x42D | w2 | Delay before IOM de-assert HPD | 1000 (0x3E8) | Min=0; Max=5000; Step=1 | NO |
| Setup | 0x758 | w1 | BIOS-TCSS handshake | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x759 | w4 | Timeout for EC USB enumeration message | 500 (0x1F4) | Min=50; Max=1000; Step=10 | NO |
| Setup | 0x75D | w4 | Timeout for EC SxEntryWait message | 1500 (0x5DC) | Min=200; Max=3000; Step=100 | NO |
| Setup | 0x761 | w4 | Timeout for EC SxExitWait message | 1500 (0x5DC) | Min=200; Max=3000; Step=100 | NO |
| Setup | 0x799 | w1 | USBC connector manager selection | Disabled (0) | Disabled=0*; Enable UCSI Device=1; Enable UCMC Device=2 | NO |
| Setup | 0x7A1 | w1 | Aux Ori Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x8CB | w1 | Control Iommu Pre-boot Behavior | Enable IOMMU during boot (1) | Disable IOMMU=0; Enable IOMMU during boot=1 | NO |
| Setup | 0x8F3 | w1 | Type C retimer TX Compliance Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x8F4 | w1 | Type C Port 0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x8F5 | w1 | Type C Port 1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x8F6 | w1 | Type C Port 2 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x8F7 | w1 | Type C Port 3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x955 | w1 | USBC and USBA Wake Capability | S3 (3) | S3=3*; S4=4 | NO |
| Setup | 0x987 | w1 | USB3 Retimer Bypass Compliance Mode Enable/Disable | Disabled (0) | Disabled=0*; Enabled=1 | NO |

## Setup → TCSS setup menu

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0xC2 | w1 | Enable the iTBT PCIe on Extra Segment | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC3 | w1 | ITBT PCIE0 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC4 | w1 | ITBT PCIE1 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC5 | w1 | ITBT PCIE2 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC6 | w1 | ITBT PCIE3 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC7 | w1 | TCSS xHCI Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC9 | w1 | ITBT DMA0 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xCA | w1 | ITBT DMA1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xCB | w1 | VCCST status of IOM | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xCD | w1 | D3 Cold Enable/Disable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xCE | w1 | D3Hot | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x40E | w1 | Tc C-State Limit | 10 (10) | Disable=0; 1=1; 2=2; 4=4; 5=5; 6=6; 7=7; 10=10 | NO |
| SaSetup | 0x43A | w1 | TC Cold On USB Connected | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x43B | w1 | TC Cold Power Saving Factor | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x43C | w1 | IOM stay in TC cold | 50 (0x32) | Min=0; Max=255; Step=0 | NO |
| SaSetup | 0x43D | w1 | IOM before entering TC cold | 10 (0xA) | Min=0; Max=255; Step=0 | NO |

## Setup → THC Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x46A | w1 | THC Port Configuration | None (0) | None=0*; THC0=1 | NO |
| PchSetup | 0x46B | w1 | Port Clock | Functional (0) | Functional=0*; DFX=1 | NO |
| PchSetup | 0x46C | w1 | THC Port Configuration | None (0) | None=0*; THC1=2 | NO |
| PchSetup | 0x46D | w1 | Port Clock | Functional (0) | Functional=0*; DFX=1 | NO |

## Setup → Thunderbolt(TM) Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x6D3 | w1 | Integrated Thunderbolt(TM) Support | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x6D7 | w1 | Wake From Thunderbolt(TM) Devices | Enabled (1) | Disabled=0; Enabled=1 | NO |
| Setup | 0x79B | w1 | Native OS security for TBT | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Trusted Computing

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x1 | w1 | Embedded Security State | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x1 | w1 | TCM State | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x2 | w1 | TPM Set to Factory Defaults | None (0) | None=0*; Clear=5 | NO |
| Setup | 0x2 | w1 | TPM Set to Factory Defaults | None (0) | None=0*; Clear=5 | NO |
| Setup | 0x2 | w1 | Pending operation | None (0) | None=0*; Clear=1 | NO |
| Setup | 0x6 | w1 | TPM Embedded Security Device | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x6 | w1 | TPM Embedded Security Device | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x6 | w1 | Security Device Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x6 | w1 | TPM Embedded Security Device | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0xE | w1 | TPM 2.0 UEFI Spec Version | TCG_2 (2) | TCG_1_2=1; TCG_2=2* | NO |
| Setup | 0xF | w1 | Platform Hierarchy | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x10 | w1 | Storage Hierarchy | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x11 | w1 | Endorsement Hierarchy | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x12 | w1 | TPM 2.0 InterfaceType | CRB (0) | CRB=0*; TIS=1 | NO |
| Setup | 0x13 | w1 | Device Select | Auto (2) | TPM 1.2=0; TPM 2.0=1; Auto=2* | NO |
| Setup | 0x13 | w1 | Device Select | Auto (2) | TPM 1.2=0; TPM 2.0=1; Auto=2* | NO |
| Setup | 0x1A | w1 | SHA-1 PCR Bank | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x1B | w1 | SHA256 PCR Bank | Enabled (2) | Disabled=0; Enabled=2 | NO |
| Setup | 0x1C | w1 | SHA384 PCR Bank | Disabled (0) | Disabled=0; Enabled=4 | NO |
| Setup | 0x1D | w1 | SHA512 PCR Bank | Disabled (0) | Disabled=0; Enabled=8 | NO |
| Setup | 0x1E | w1 | SM3_256 PCR Bank | Disabled (0) | Disabled=0; Enabled=1 | NO |
| Setup | 0x20 | w1 | Physical Presence Spec Version | 1.3 (1) | 1.2=0; 1.3=1* | NO |
| Setup | 0x21 | w1 | Disable Block Sid | Disabled (0) | Enabled=1; Disabled=0* | NO |
| Setup | 0x21 | w1 | Disable Block Sid | Disabled (0) | Enabled=1; Disabled=0* | NO |

## Setup → USB Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| PchSetup | 0x27 | w1 | USB Port Disable Override | Disable (0) | Disable=0; Select Per-Pin=1 | NO |
| PchSetup | 0x28 | w1 | USB HS Physical Connector #0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x29 | w1 | USB HS Physical Connector #1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2A | w1 | USB HS Physical Connector #2 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2B | w1 | USB HS Physical Connector #3 | Disabled (0) | Disabled=0; Enabled=1* | SI |
| PchSetup | 0x2C | w1 | USB HS Physical Connector #4 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2D | w1 | USB HS Physical Connector #5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x2E | w1 | USB HS Physical Connector #6 | Disabled (0) | Disabled=0; Enabled=1* | SI |
| PchSetup | 0x2F | w1 | USB HS Physical Connector #7 | Disabled (0) | Disabled=0; Enabled=1* | SI |
| PchSetup | 0x30 | w1 | USB HS Physical Connector #8 | Disabled (0) | Disabled=0; Enabled=1* | SI |
| PchSetup | 0x31 | w1 | USB HS Physical Connector #9 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x32 | w1 | USB HS Physical Connector #10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x33 | w1 | USB HS Physical Connector #11 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x34 | w1 | USB HS Physical Connector #12 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x35 | w1 | USB HS Physical Connector #13 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x38 | w1 | USB SS Physical Connector #0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x39 | w1 | USB SS Physical Connector #1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x3A | w1 | USB SS Physical Connector #2 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x3B | w1 | USB SS Physical Connector #3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x3C | w1 | USB SS Physical Connector #4 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x3D | w1 | USB SS Physical Connector #5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x3E | w1 | USB SS Physical Connector #6 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x3F | w1 | USB SS Physical Connector #7 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x40 | w1 | USB SS Physical Connector #8 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x41 | w1 | USB SS Physical Connector #9 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x42 | w1 | USB PDO Programming | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x43 | w1 | USB Overcurrent | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x44 | w1 | USB Overcurrent Lock | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x46 | w1 | USB2 PHY Sus Well Power Gating | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x47 | w1 | xDCI Support | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x6C6 | w1 | XHCI LTR Mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| Setup | 0x61 | w1 | USB Sensor Hub | Disabled (0) | Enabled=1; Disabled=0* | NO |
| UsbSupport | 0x0 | w1 | USB Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| UsbSupport | 0x1 | w1 | Legacy USB Support | Enabled (0) | Enabled=0*; Disabled=1; Auto=2 | NO |
| UsbSupport | 0x2 | w1 | EHCI Hand-off | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| UsbSupport | 0x8 | w1 | Device reset time-out | 20 sec (1) | 10 sec=0; 20 sec=1*; 30 sec=2; 40 sec=3 | NO |
| UsbSupport | 0x9 | w1 | USB transfer time-out | 20 sec (20) | 1 sec=1; 5 sec=5; 10 sec=10; 20 sec=20* | NO |
| UsbSupport | 0xA | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0xB | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0xC | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0xD | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0xE | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0xF | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x10 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x11 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x12 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x13 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x14 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x15 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x16 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x17 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x18 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x19 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x1A | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x1B | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x1C | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x1D | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x1E | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x1F | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x20 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x21 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x22 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x23 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x24 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x25 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x26 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x27 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x28 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x29 | w1 | N/A | Auto (0) | Auto=0*; Floppy=1; Forced FDD=2; Hard Disk=3; CD-ROM=4 | NO |
| UsbSupport | 0x2A | w1 | XHCI Legacy Support | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| UsbSupport | 0x2B | w1 | XHCI Hand-off | Enabled (1) | Enabled=1; Disabled=0 | NO |
| UsbSupport | 0x2C | w1 | Device power-up delay | Auto (0) | Auto=0*; Manual=1 | NO |
| UsbSupport | 0x2D | w1 | Device power-up delay in seconds | 5 (0x5) | Min=1; Max=40; Step=1 | NO |
| UsbSupport | 0x2E | w1 | USB 2.0 Controller Mode | HiSpeed (1) | HiSpeed=1*; FullSpeed=0 | NO |
| UsbSupport | 0x2F | w1 | USB Mass Storage Driver Support | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → Uncore

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x23B | w1 | Uncore Voltage Mode | Adaptive (0) | Adaptive=0*; Override=1 | NO |
| CpuSetup | 0x23C | w2 | Uncore Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| CpuSetup | 0x23E | w2 | Uncore Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| SaSetup | 0x1E6 | w2 | Uncore Voltage Offset | 50 (0x32) | Min=0; Max=1000; Step=1 | SI |
| SaSetup | 0x1E8 | w1 | Offset Prefix | - (1) | +=0*; -=1 | SI |

## Setup → VCCIN AUX Voltage Overrides

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x245 | w1 | VCCIN AUX Overrides Enable | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| CpuSetup | 0x246 | w2 | VCCIN AUX Voltage Value | 1.8 V (Default) (1800) | 1.8 V (Default)=1800*; 1.9 V=1900; 2.0 V=2000 | NO |

## Setup → VMD setup menu

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x101 | w1 | Enable VMD controller | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x106 | w1 | VMD Config Bar Size | 25 (0x19) | Min=20; Max=27; Step=1 | NO |
| SaSetup | 0x107 | w1 | VMD Config Bar Attributes | VMD 64bit non prefetch (1) | VMD 64bit prefetch=2; VMD 32bit non prefetch=0; VMD 64bit non prefetch=1* | NO |
| SaSetup | 0x108 | w1 | VMD Mem Bar1 Size | 25 (0x19) | Min=20; Max=39; Step=1 | NO |
| SaSetup | 0x109 | w1 | VMD Mem Bar1 Attributes | VMD 64bit non prefetch (1) | VMD 32bit non prefetch=0; VMD 64bit non prefetch=1*; VMD 64bit prefetch=2 | NO |
| SaSetup | 0x10A | w1 | VMD Mem Bar2 Size | 20 (0x14) | Min=20; Max=39; Step=1 | NO |
| SaSetup | 0x10B | w1 | VMD Mem Bar2 Attributes | VMD 64bit non prefetch (1) | VMD 32bit non prefetch=0; VMD 64bit non prefetch=1*; VMD 64bit prefetch=2 | NO |
| SaSetup | 0x110 | w1 | RAID0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x111 | w1 | RAID1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x112 | w1 | RAID10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x113 | w1 | RAID5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x114 | w1 | Intel Rapid Recovery Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x115 | w1 | RRT volumes can span internal and eSATA drives | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x116 | w1 | Intel(R) Optane(TM) Memory | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x392 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x393 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x394 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x395 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x396 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x397 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x398 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x399 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39A | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39B | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39C | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39D | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39E | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39F | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A0 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A1 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A2 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A3 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A4 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A5 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A6 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A7 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A8 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A9 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AA | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AB | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AC | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AD | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AE | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AF | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3B0 | w1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x428 | w1 | Enable VMD Global Mapping | Enabled (1) | Disabled=0; Enabled=1* | NO |

## Setup → VT-d Debug Settings

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| SaSetup | 0x93 | w1 | IGD VTD Enable | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x94 | w1 | IPU VTD Enable | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x95 | w1 | IOP VTD Enable | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x96 | w1 | ITBT VTD Enable | Enabled (1) | Enabled=1*; Disabled=0 | NO |

## Setup → VTIO

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x765 | w1 | Enable VTIO Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x766 | w1 | Expose CIO2 SDEV Entry | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x767 | w1 | Expose ISP SDEV Entry | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x768 | w1 | Expose HECI SDEV Entry | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x769 | w1 | Expose SPI1 Dev 1E Fun 2 SDEV Entry | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x76A | w1 | Expose SPI2 Dev 1E Fun 3 SDEV Entry | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x76B | w1 | Expose XHCI SDEV Entry | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| Setup | 0x76E | w2 | Number of Sensor Entries | 2 (0x2) | Min=0; Max=2; Step=0 | NO |
| Setup | 0x770 | w2 | Number of Sensor Entries | 0 (0x0) | Min=0; Max=2; Step=0 | NO |
| Setup | 0x772 | w2 | Number of Sensor Entries | 1 (0x1) | Min=0; Max=2; Step=0 | NO |
| Setup | 0x774 | w2 | Number of Sensor Entries | 1 (0x1) | Min=0; Max=2; Step=0 | NO |
| Setup | 0x778 | w2 | Sensor Entry 1 | 1 (0x1) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x77A | w2 | Sensor Entry 1 | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x77C | w2 | Sensor Entry 1 | 1 (0x1) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x77E | w2 | Sensor Entry 1 | 1 (0x1) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x782 | w2 | Sensor Entry 2 | 133 (0x85) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x784 | w2 | Sensor Entry 2 | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x786 | w2 | Sensor Entry 2 | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x788 | w2 | Sensor Entry 2 | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7A6 | w1 | Number of USB Devices | 2 (0x2) | Min=1; Max=2; Step=0 | NO |
| Setup | 0x7A7 | w1 | Attributes | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7A8 | w1 | Attributes | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7A9 | w1 | Root Port Number | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7AA | w1 | Root Port Number | 1 (0x1) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7AB | w2 | VID | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7AD | w2 | VID | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7AF | w2 | PID | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7B1 | w2 | PID | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7B3 | w2 | Revision | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7B5 | w2 | Revision | 0 (0x0) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7B7 | w1 | Interface Number | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7B8 | w1 | Interface Number | 0 (0x0) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7B9 | w1 | Class | 14 (0xE) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7BA | w1 | Class | 14 (0xE) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7BB | w1 | Subclass | 1 (0x1) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7BC | w1 | Subclass | 1 (0x1) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7BD | w1 | Protocol | 1 (0x1) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7BE | w1 | Protocol | 1 (0x1) | Min=0; Max=255; Step=0 | NO |
| Setup | 0x7BF | w2 | ACPI Path String Offset | 52 (0x34) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7C1 | w2 | ACPI Path String Offset | 52 (0x34) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7C3 | w2 | ACPI Path String Length | 29 (0x1D) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7C5 | w2 | ACPI Path String Length | 28 (0x1C) | Min=0; Max=65535; Step=0 | NO |
| Setup | 0x7C7 | w8 | Firmware Hash [63:0] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7CF | w8 | Firmware Hash [127:64] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7D7 | w8 | Firmware Hash [191:128] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7DF | w8 | Firmware Hash [255:192] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7E7 | w8 | Firmware Hash [63:0] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7EF | w8 | Firmware Hash [127:64] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7F7 | w8 | Firmware Hash [191:128] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x7FF | w8 | Firmware Hash [255:192] | 0 (0x0) | Min=0; Max=18446744073709551615; Step=1 | NO |
| Setup | 0x807 | w96 | ACPI Path Name | — | MinSize=1; MaxSize=48 | NO |
| Setup | 0x869 | w96 | ACPI Path Name | — | MinSize=1; MaxSize=48 | NO |
| Setup | 0x8CD | w1 | Flags | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| Setup | 0x8CE | w1 | Flags | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| Setup | 0x8CF | w1 | Flags | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| Setup | 0x8D0 | w1 | Flags | 0 (0x0) | Min=0; Max=1; Step=0 | NO |
| Setup | 0x8D1 | w1 | Flags | 0 (0x0) | Min=0; Max=1; Step=0 | NO |

## Setup → Voltage PLL Trim Controls

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| CpuSetup | 0x161 | w1 | Core PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| CpuSetup | 0x162 | w1 | GT PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| CpuSetup | 0x163 | w1 | Ring PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| CpuSetup | 0x164 | w1 | System Agent PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| CpuSetup | 0x165 | w1 | Memory Controller PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |

## Setup → WWAN Configuration

| VarStore | Offset | Ancho | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|---|
| Setup | 0x757 | w1 | WWAN Device | Disabled (0) | Disabled=0*; 4G - 7360/7560=1; 5G - M80=2 | NO |
| Setup | 0x7A5 | w1 | WWAN Reset Workaround | Enabled (1) | Disabled=0; Enabled=1* | NO |
