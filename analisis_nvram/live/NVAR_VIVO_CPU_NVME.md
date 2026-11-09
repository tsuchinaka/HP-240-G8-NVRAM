# CPU, NVMe, PCIe y memoria — valores vivos

## CPU

| Dato | Valor |
|---|---|
| Modelo | 11th Gen Intel Core i3-1115G4 |
| Núcleos / hilos | 2 / 4 |
| Frecuencia base / turbo | 3.00 GHz / 4.10 GHz |
| Caché L3 | 6 MiB |
| Microcódigo | 0xBE |
| Gobernador actual | powersave (EPP: performance) |
| VT-x / VT-d | Enabled / Enabled |
| Hyper-Threading | Enabled (1) |
| Turbo Mode | Enabled (1) |
| Speed Shift | Enabled (1) |
| Package C-State Limit | Auto (255) |
| Power Limit 1 (PL1) | 28000 (0x6D60) mW |
| Power Limit 2 (PL2) | 35000 (0x88B8) mW |
| Power Limit 4 (PL4) | 48000 (0xBB80) mW |
| Platform PL1 | 28000 (0x6D60) mW |
| Platform PL2 | 35000 (0x88B8) mW |
| OverClocking Feature | Enabled (1) |
| Core Voltage Offset | 50 (0x32) (- (1)) |
| Ring Voltage Offset | 50 (0x32) (- (1)) |
| Uncore Voltage Offset | 50 (0x32) (- (1)) |
| GT Voltage Offset | 50 (0x32) (- (1)) |
| Turbo Ratio 1–8 cores | 41 (0x29) … 41 (0x29) |

### Todos los ajustes de CPU / power
| Offset | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|
| 0x1 | CPU Flex Ratio Settings | 30 (0x1E) | Min=0; Max=63; Step=0 | SI |
| 0x3 | CPU Flex Ratio Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| 0x5 | Hyper-Threading | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x9 | Intel(R) SpeedStep(tm) | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0xA | Race To Halt (RTH) | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0xB | Intel(R) Speed Shift Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0xC | Intel(R) Turbo Boost Max Technology 3.0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0xF | HwP Autonomous Per Core P State | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x10 | HwP Autonomous EPP Grouping | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x12 | HwP Fast MSR Support | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x13 | Boot performance mode | Turbo Performance (2) | Max Battery=0; Max Non-Turbo Performance=1; Turbo Performance=2 | NO |
| 0x15 | Enhanced C-states | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x16 | Turbo Mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x17 | Power Limit 1 | 28000 (0x6D60) | Min=0; Max=4095875; Step=125 | SI |
| 0x1B | Power Limit 1 Override | Enabled (1) | Disabled=0; Enabled=1 | SI |
| 0x1C | Power Limit 1 Time Window | 28 (28) | 0=0; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6; 7=7; 8=8; 10=10; 12=12; 14=14; 16=16; 20=20; 24=24; 28=28; 32=32; 40=40; 48=48; 56=56; 64=64; 80=80; 96=96; 112=112; 128=128 | SI |
| 0x1D | Power Limit 2 Override | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x1E | Power Limit 2 | 35000 (0x88B8) | Min=0; Max=4095875; Step=125 | SI |
| 0x2A | Power Limit 4 Override | Enabled (1) | Disabled=0; Enabled=1 | NO |
| 0x2B | Power Limit 4 | 48000 (0xBB80) | Min=0; Max=1023875; Step=125 | SI |
| 0x2F | Power Limit 4 Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| 0x30 | Package Power Limit MSR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| 0x31 | Platform PL1 Enable | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| 0x32 | Platform PL1 Power | 28000 (0x6D60) | Min=0; Max=4095875; Step=125 | SI |
| 0x36 | Platform PL1 Time Window | 0 (0) | 0=0*; 1=1; 2=2; 3=3; 4=4; 5=5; 6=6; 7=7; 8=8; 10=10; 12=12; 14=14; 16=16; 20=20; 24=24; 28=28; 32=32; 40=40; 48=48; 56=56; 64=64; 80=80; 96=96; 112=112; 128=128 | NO |
| 0x37 | Platform PL2 Enable | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| 0x38 | Platform PL2 Power | 35000 (0x88B8) | Min=0; Max=4095875; Step=125 | NO |
| 0x3C | Energy Efficient P-state | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x3E | C-State Auto Demotion | C1 (1) | Disabled=0; C1=1* | NO |
| 0x3F | C-State Un-demotion | C1 (1) | Disabled=0; C1=1* | NO |
| 0x40 | Package C-State Demotion | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x41 | Package C-State Un-demotion | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x42 | Thermal Monitor | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x4A | HDC Control | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x4B | Package C State Limit | Auto (255) | C0/C1=0; C2=1; C3=2; C6=3; C7=4; C7S=5; C8=6; C9=7; C10=8; Cpu Default=254; Auto=255 | NO |
| 0x81 | Max P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x82 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x83 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x84 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x85 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x86 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x87 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x88 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x89 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x8A | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x8B | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x8C | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x8D | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x8E | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x8F | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x90 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x91 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x92 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x93 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x94 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x95 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x96 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x97 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x98 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x99 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x9A | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x9B | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x9C | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x9D | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x9E | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0x9F | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA0 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA1 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA2 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA3 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA4 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA5 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA6 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA7 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA8 | P-State Ratio | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xA9 | Max P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xAA | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xAB | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xAC | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xAD | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xAE | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xAF | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB0 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB1 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB2 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB3 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB4 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB5 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB6 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB7 | P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB8 | Min P-State Ratio (Max 16 table) | 0 (0x0) | Min=0; Max=127; Step=0 | NO |
| 0xB9 | Intel (VMX) Virtualization Technology | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0xC7 | EC Turbo Control Mode | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| 0xD6 | 1-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xD7 | 2-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xD8 | 3-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xD9 | 4-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xDA | 5-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xDB | 6-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xDC | 7-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xDD | 8-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | Min=0; Max=83; Step=1 | SI |
| 0xE5 | C6DRAM | Enabled (1) | Disabled=0; Enabled=1 | NO |
| 0x130 | Energy Efficient Turbo | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x135 | OverClocking Feature | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| 0x13B | Core Voltage Offset | 50 (0x32) | Min=0; Max=1000; Step=1 | SI |
| 0x13D | Offset Prefix | - (1) | +=0*; -=1 | SI |
| 0x13E | Core Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| 0x140 | AVX2 Ratio Offset | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| 0x141 | AVX512 Ratio Offset | 0 (0x0) | Min=0; Max=31; Step=1 | NO |
| 0x147 | Ring Voltage Offset | 50 (0x32) | Min=0; Max=1000; Step=1 | SI |
| 0x149 | Offset Prefix | - (1) | +=0*; -=1 | SI |
| 0x14A | Ring Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| 0x161 | Core PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| 0x162 | GT PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| 0x163 | Ring PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| 0x164 | System Agent PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| 0x165 | Memory Controller PLL Voltage Offset | 0 (0x0) | Min=0; Max=63; Step=1 | NO |
| 0x172 | Intel(R) Speed Shift Technology Interrupt Control | Enabled (1) | Disabled=0; Enabled=1* | NO |
| 0x17A | Min Ring Ratio Limit | 0 (0x0) | Min=0; Max=85; Step=1 | NO |
| 0x17C | Max Ring Ratio Limit | 0 (0x0) | Min=0; Max=85; Step=1 | NO |
| 0x195 | AVX2 Voltage Guardband Scale Factor | 0 (0x0) | Min=0; Max=200; Step=1 | NO |
| 0x196 | AVX512 Voltage Guardband Scale Factor | 0 (0x0) | Min=0; Max=200; Step=1 | NO |
| 0x1BF | VF Point 1 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C0 | VF Point 2 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C1 | VF Point 3 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C2 | VF Point 4 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C3 | VF Point 5 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C4 | VF Point 6 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C5 | VF Point 7 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C6 | VF Point 8 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C7 | VF Point 9 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C8 | VF Point 10 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1C9 | VF Point 11 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1CA | VF Point 12 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1CB | VF Point 13 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x1CC | VF Point 14 Offset Prefix | + (0) | +=0*; -=1 | NO |
| 0x21E | Per Core Ratio Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| 0x229 | AVX | Enabled (0) | Enabled=0*; Disabled=1 | NO |
| 0x22A | AVX3 | Enabled (0) | Enabled=0*; Disabled=1 | NO |
| 0x23B | Uncore Voltage Mode | Adaptive (0) | Adaptive=0*; Override=1 | NO |
| 0x23C | Uncore Voltage Override | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| 0x23E | Uncore Extra Turbo Voltage | 0 (0x0) | Min=0; Max=2000; Step=1 | NO |
| 0x244 | Package C State Limit | 200 (0xC8) | Min=0; Max=255; Step=1 | NO |

## NVMe / PCIe / almacenamiento

| Dato | Valor |
|---|---|
| NVMe | ADATA LEGEND 710 238.5 GiB |
| Firmware | VC0S036P |
| Serie | 2N322LQDHG2L |
| Enlace PCIe | 8.0 GT/s x4 (PCIe 3.0 x4) |
| Controlador | NVMe nativo, PCI 01:00.0 |
| VMD Controller | Disabled (0) |
| VMD Global Mapping | Enabled (1) |
| Root Port 5 (NVMe) | Enabled (1) |
| Root Port 9 (WiFi) / 10 (Ethernet) | Enabled (1) / Enabled (1) |
| ASPM RP5 / RP9 / RP10 | L1 (2) / Disabled (0) / L1 (2) |
| L1 Substates RP5 / RP10 | L1.1 & L1.2 (2) / L1.1 & L1.2 (2) |
| SATA Mode | AHCI (0) |
| SATA Controller | Enabled (1) |
| Intel RST/Optane | RstOptaneConfig=0, HpOptaneStatus=0, IntelVmdOsVariable=0 |
| Above 4G Decoding | Enabled (1) |
| Re-Size BAR | Disabled (0) |
| PCIE Resizable BAR (SA) | Disabled (0) |
| Temperatura NVMe | 34.9 °C |

### Todos los ajustes NVMe/PCIe/almacenamiento
| VarStore | Offset | Ajuste | Valor vivo | Opciones | Cambió |
|---|---|---|---|---|---|
| PchSetup | 0x21 | Port 80h Redirection | LPC Bus (0) | LPC Bus=0*; PCIE Bus=1 | NO |
| PchSetup | 0x23 | Pcie Pll SSC | Auto (255) | Auto=255*; 0.0%=0; 0.1%=1; 0.2%=2; 0.3%=3; 0.4%=4; 0.5%=5; 0.6%=6; 0.7%=7; 0.8%=8; 0.9%=9; 1.0%=10; 1.1%=11; 1.2%=12; 1.3%=13; 1.4%=14; 1.5%=15; 1.6%=16; 1.7%=17; 1.8%=18; 1.9%=19; 2.0%=20; Disable=254 | NO |
| PchSetup | 0x48 | SATA Controller(s) | Enabled (1) | Enabled=1; Disabled=0 | NO |
| PchSetup | 0x49 | SATA Mode Selection | AHCI (0) | AHCI=0*; RAID=1 | NO |
| PchSetup | 0x4A | Sata Interrupt Selection | Msix (0) | Msix=0*; Msi=1; Legacy=2 | NO |
| PchSetup | 0x73 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x74 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x75 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x76 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x77 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x78 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x79 | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x7A | SATA Device Type | Hard Disk Drive (0) | Hard Disk Drive=0*; Solid State Drive=1 | NO |
| PchSetup | 0x7B | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7C | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7D | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7E | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x7F | Topology | Unknown (0) | Unknown=0; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x80 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x81 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x82 | Topology | Unknown (0) | Unknown=0*; ISATA=1; Direct Connect=2; Flex=3; M2=4 | NO |
| PchSetup | 0x83 | RAID0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x84 | RAID1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x85 | RAID10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x86 | RAID5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x8B | IRRT Only on eSATA | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x8E | RST Force Form | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x90 | System Acceleration with Intel(R) Optane(TM) Memory | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x92 | RAID Device ID | Client (0) | Client=0*; Alternate=1; Server=2 | NO |
| PchSetup | 0x94 | SATA Test Mode | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PchSetup | 0x95 | SATA Port 0 DevSlp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x96 | SATA Port 1 DevSlp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x97 | SATA Port 2 DevSlp | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x98 | SATA Port 3 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x99 | SATA Port 4 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9A | SATA Port 5 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9B | SATA Port 6 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x9C | SATA Port 7 DevSlp | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xBD | PCIe Storage Dev On Port 1 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xBE | PCIe Storage Dev On Port 2 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xBF | PCIe Storage Dev On Port 3 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC0 | PCIe Storage Dev On Port 4 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC1 | PCIe Storage Dev On Port 5 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC2 | PCIe Storage Dev On Port 6 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC3 | PCIe Storage Dev On Port 7 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC4 | PCIe Storage Dev On Port 8 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC5 | PCIe Storage Dev On Port 9 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC6 | PCIe Storage Dev On Port 10 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC7 | PCIe Storage Dev On Port 11 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC8 | PCIe Storage Dev On Port 12 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xC9 | PCIe Storage Dev On Port 13 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCA | PCIe Storage Dev On Port 14 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCB | PCIe Storage Dev On Port 15 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCC | PCIe Storage Dev On Port 16 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCD | PCIe Storage Dev On Port 17 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCE | PCIe Storage Dev On Port 18 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xCF | PCIe Storage Dev On Port 19 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD0 | PCIe Storage Dev On Port 20 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD1 | PCIe Storage Dev On Port 21 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD2 | PCIe Storage Dev On Port 22 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD3 | PCIe Storage Dev On Port 23 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xD4 | PCIe Storage Dev On Port 24 | Not RST Controlled (0) | RST Controlled=1; Not RST Controlled=0* | NO |
| PchSetup | 0xF9 | PCI Express Root Port 1 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xFA | PCI Express Root Port 2 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xFB | PCI Express Root Port 3 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xFC | PCI Express Root Port 4 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0xFD | PCI Express Root Port 5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0xFE | PCI Express Root Port 6 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0xFF | PCI Express Root Port 7 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x100 | PCI Express Root Port 8 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x101 | PCI Express Root Port 9 | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| PchSetup | 0x102 | PCI Express Root Port 10 | Enabled (1) | Disabled=0*; Enabled=1 | SI |
| PchSetup | 0x103 | PCI Express Root Port 11 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x104 | PCI Express Root Port 12 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x105 | PCI Express Root Port 13 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x106 | PCI Express Root Port 14 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x107 | PCI Express Root Port 15 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x108 | PCI Express Root Port 16 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x109 | PCI Express Root Port 17 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x10A | PCI Express Root Port 18 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x10B | PCI Express Root Port 19 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x10C | PCI Express Root Port 20 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x10D | PCI Express Root Port 21 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x10E | PCI Express Root Port 22 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x10F | PCI Express Root Port 23 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x110 | PCI Express Root Port 24 | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x111 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x112 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x113 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x114 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x115 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x116 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x117 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x118 | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x119 | ASPM Mode | Disabled (0) | Disabled=0; Auto=2* | SI |
| PchSetup | 0x11A | ASPM | L1 (2) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | SI |
| PchSetup | 0x11B | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x11C | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x11D | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x11E | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x11F | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x120 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x121 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x122 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x123 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x124 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x125 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x126 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x127 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x128 | ASPM | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x249 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x24A | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x24B | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x24C | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x24D | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x24E | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x24F | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x250 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x251 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x252 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x253 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x254 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x255 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x256 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x257 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x258 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x259 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x25A | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x25B | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x25C | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x25D | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x25E | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x25F | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x260 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3 | NO |
| PchSetup | 0x279 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x27A | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x27B | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x27C | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x27D | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x27E | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x27F | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x280 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x281 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x282 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x283 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x284 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x285 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x286 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x287 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x288 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x289 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x28A | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x28B | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x28C | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x28D | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x28E | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x28F | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x290 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| PchSetup | 0x2F1 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F2 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F3 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F4 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F5 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F6 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F7 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F8 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2F9 | Connection Type | Slot (1) | Built-in=0*; Slot=1 | SI |
| PchSetup | 0x2FA | Connection Type | Slot (1) | Built-in=0*; Slot=1 | SI |
| PchSetup | 0x2FB | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2FC | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2FD | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2FE | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x2FF | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x300 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x301 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x302 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x303 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x304 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x305 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x306 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x307 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x308 | Connection Type | Built-in (0) | Built-in=0*; Slot=1 | NO |
| PchSetup | 0x309 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x30B | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x30D | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x30F | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x311 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x313 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x315 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x317 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x319 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x31B | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x31D | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x31F | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x321 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x323 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x325 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x327 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x329 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x32B | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x32D | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x32F | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x331 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x333 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x335 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x337 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| PchSetup | 0x339 | PCIe function swap | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x33A | PCIe EQ override | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PchSetup | 0x33B | PCIe EQ method | PCIe hardware EQ (0) | PCIe hardware EQ=0*; PCIe fixed EQ=1 | NO |
| PchSetup | 0x33C | PCIe EQ mode | Use presets during EQ (0) | Use presets during EQ=0*; Use coefficients during EQ=1 | NO |
| PchSetup | 0x361 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x362 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x363 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x364 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x365 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x366 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x367 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x368 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x369 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x36A | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x36B | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x36C | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x36D | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x36E | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x36F | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x370 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x371 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x372 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x373 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x374 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x375 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x376 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x377 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x378 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| PchSetup | 0x379 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x37A | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x37B | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x37C | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x37D | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x37E | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x37F | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x380 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x381 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x382 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x383 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x384 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x385 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x386 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x387 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x388 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x389 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x38A | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x38B | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x38C | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x38D | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x38E | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x38F | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x390 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x451 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x452 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x453 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x454 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x455 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x456 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x457 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x458 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x459 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x45A | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x45B | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x45C | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x45D | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x45E | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x45F | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x460 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x461 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x462 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x463 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x464 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x465 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x466 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x467 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x468 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| PchSetup | 0x469 | DMI Link ASPM Control | Auto (4) | Disabled=0; L0s=1; L1=2; L0sL1=3; Auto=4* | NO |
| PchSetup | 0x66F | SATA Thermal Setting | Suggested Setting (1) | Suggested Setting=1*; Manual=0 | NO |
| PchSetup | 0x6C6 | XHCI LTR Mode | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x52 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x53 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x54 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x55 | ASPM | Auto (4) | Disabled=0; Auto=4*; ASPM L0s=1; ASPM L1=2; ASPM L0sL1=3 | NO |
| SaSetup | 0x56 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x57 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x58 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x59 | Enable Root Port | Auto (2) | Disabled=0; Enabled=1; Auto=2* | NO |
| SaSetup | 0x62 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x63 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x64 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x65 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x66 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x67 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x68 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x69 | OBFF | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x6A | Program PCIe ASPM after OpROM | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x88 | Above 4GB MMIO BIOS assignment | Enabled (1) | Enabled=1*; Disabled=0 | NO |
| SaSetup | 0x97 | DMI Max Link Speed | Gen3 (3) | Auto=0; Gen1=1; Gen2=2; Gen3=3* | NO |
| SaSetup | 0xBB | Select PCIE Card | Auto (2) | Auto=2*; Elk Creek 4=0; PEG Eval=1 | NO |
| SaSetup | 0xC2 | Enable the iTBT PCIe on Extra Segment | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC3 | ITBT PCIE0 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC4 | ITBT PCIE1 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC5 | ITBT PCIE2 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC6 | ITBT PCIE3 Root Port | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC7 | TCSS xHCI Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xC8 | TCSS xDCI Support | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xD3 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xD4 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xD5 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xD6 | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0xF7 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xF8 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xF9 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFA | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFB | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFC | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFD | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0xFE | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x101 | Enable VMD controller | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x106 | VMD Config Bar Size | 25 (0x19) | Min=20; Max=27; Step=1 | NO |
| SaSetup | 0x107 | VMD Config Bar Attributes | VMD 64bit non prefetch (1) | VMD 64bit prefetch=2; VMD 32bit non prefetch=0; VMD 64bit non prefetch=1* | NO |
| SaSetup | 0x108 | VMD Mem Bar1 Size | 25 (0x19) | Min=20; Max=39; Step=1 | NO |
| SaSetup | 0x109 | VMD Mem Bar1 Attributes | VMD 64bit non prefetch (1) | VMD 32bit non prefetch=0; VMD 64bit non prefetch=1*; VMD 64bit prefetch=2 | NO |
| SaSetup | 0x10A | VMD Mem Bar2 Size | 20 (0x14) | Min=20; Max=39; Step=1 | NO |
| SaSetup | 0x10B | VMD Mem Bar2 Attributes | VMD 64bit non prefetch (1) | VMD 32bit non prefetch=0; VMD 64bit non prefetch=1*; VMD 64bit prefetch=2 | NO |
| SaSetup | 0x110 | RAID0 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x111 | RAID1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x112 | RAID10 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x113 | RAID5 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x115 | RRT volumes can span internal and eSATA drives | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x116 | Intel(R) Optane(TM) Memory | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x12C | LTR L1.2 Threshold Value | 0 (0x0) | Min=0; Max=1023; Step=1 | NO |
| SaSetup | 0x12E | LTR L1.2 Threshold Scale | 0 (0x0) | Min=0; Max=5; Step=1 | NO |
| SaSetup | 0x135 | NVMe Hold Disable Bit | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x17E | First Point Frequency | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x186 | First Point Gear | 0 (0x0) | Min=0; Max=2; Step=1 | NO |
| SaSetup | 0x214 | PCI Express Root Port 1 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x215 | PCI Express Root Port 2 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x216 | PCI Express Root Port 3 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x217 | PCI Express Root Port 4 | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x218 | PCIE1   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x219 | PCIE2   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21A | PCIE3   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21B | PCIE4   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21C | PCIE5   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21D | PCIE6   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21E | PCIE7   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x21F | PCIE8   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x220 | PCIE9   Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x221 | PCIE10  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x222 | PCIE11  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x223 | PCIE12  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x224 | PCIE13  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x225 | PCIE14  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x226 | PCIE15  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x227 | PCIE16  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x228 | PCIE17  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x229 | PCIE18  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22A | PCIE19  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22B | PCIE20  Cm | 6 (0x6) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22C | PCIE1   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22D | PCIE2   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22E | PCIE3   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x22F | PCIE4   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x230 | PCIE5   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x231 | PCIE6   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x232 | PCIE7   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x233 | PCIE8   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x234 | PCIE9   Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x235 | PCIE10  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x236 | PCIE11  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x237 | PCIE12  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x238 | PCIE13  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x239 | PCIE14  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23A | PCIE15  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23B | PCIE16  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23C | PCIE17  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23D | PCIE18  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23E | PCIE19  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x23F | PCIE29  Cp | 2 (0x2) | Min=0; Max=63; Step=1 | NO |
| SaSetup | 0x244 | PCIe function swap | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x2C7 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2C8 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2C9 | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2CA | Connection Type | Slot (1) | Built-in=0; Slot=1* | NO |
| SaSetup | 0x2FF | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x300 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x301 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x302 | PCIe Speed | Auto (0) | Auto=0*; Gen1=1; Gen2=2; Gen3=3; Gen4=4 | NO |
| SaSetup | 0x30B | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x30C | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x30D | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x30E | ASPM | Disabled (0) | Disabled=0*; L1=2 | NO |
| SaSetup | 0x30F | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x310 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x311 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x312 | L1 Substates | L1.1 & L1.2 (2) | Disabled=0; L1.1=1; L1.1 & L1.2=2* | NO |
| SaSetup | 0x327 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x329 | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x32B | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x32D | Detect Timeout | 0 (0x0) | Min=0; Max=65535; Step=1 | NO |
| SaSetup | 0x33B | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x33C | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x33D | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x33E | LTR | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x33F | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x340 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x341 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x342 | LTR Lock | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x363 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x364 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x365 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x366 | Force LTR Override | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x38E | DMI Gen3 ASPM | ASPM L1 (2) | Disabled=0; Auto=4; ASPM L0s=1; ASPM L1=2*; ASPM L0sL1=3 | NO |
| SaSetup | 0x38F | DMI Gen3 ASPM Control | ASPM L1 (2) | Disabled=0; Auto=4; ASPM L0s=1; ASPM L1=2*; ASPM L0sL1=3 | NO |
| SaSetup | 0x392 | Map this Root Port under VMD | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x393 | Map this Root Port under VMD | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x394 | Map this Root Port under VMD | Disabled (0) | Disabled=0; Enabled=1* | SI |
| SaSetup | 0x395 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x396 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x397 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x398 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x399 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39A | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39B | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39C | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39D | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39E | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x39F | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A0 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A1 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A2 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A3 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A4 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A5 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A6 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A7 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A8 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3A9 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AA | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AB | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AC | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AD | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AE | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3AF | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x3B0 | Map this Root Port under VMD | Disabled (0) | Disabled=0*; Enabled=1 | NO |
| SaSetup | 0x410 | Dp-In Connection Policy | Internal Only (0) | Internal Only=0*; External First=1 | NO |
| SaSetup | 0x428 | Enable VMD Global Mapping | Enabled (1) | Disabled=0; Enabled=1* | NO |
| SaSetup | 0x431 | PCIE Resizable BAR Support | Disabled (0) | Enabled=1; Disabled=0* | NO |
| PCI_COMMON | 0x1 | Restore PCIE Registers | Disabled (0) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x2 | Hot-Plug Support | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x3 | Above 4G Decoding | Enabled (1) | Disabled=0; Enabled=1 | NO |
| PCI_COMMON | 0x4 | Re-Size BAR Support | Disabled (0) | Disabled=0; Enabled=1 | NO |

## Memoria

| Dato | Valor |
|---|---|
| Total | 15.9 GiB (16 GB): 2×8 GB DDR4-2667 |
| Slots | 2 (ocupados), máximo 32 GB |
| Memoria usada / disponible | 4.5 GiB / 10 GiB |
| Voltaje | 1.20 Volts (1200) |
| Memory Ratio | 20 (0x14) |
| tCL | 19 (0x13) |
| tCWL | 18 (0x12) |
| tFAW | 28 (0x1C) |
| tRAS | 43 (0x2B) |
| tRCD/tRP | 19 (0x13) |
| tREFI | 10400 (0x28A0) |
| tRFC | 467 (0x1D3) |
| tRTP | 10 (0xA) |
| tWR | 20 (20) |
| NMode | 1 (0x1) |

## Gráficos

| Dato | Valor |
|---|---|
| iGPU | Intel UHD Graphics G4 (Tiger Lake GT2) |
| Driver | i915 |
| Internal Graphics | Enabled (1) |
| DVMT Pre-Allocated | 128M (4) |
| DVMT Total Gfx Mem | MAX (3) |
| Primary Display | Auto (3) |