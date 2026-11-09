# Ajustes NVRAM que difieren del default del binario

Total: **92** offsets.

| VarStore | Offset | Ajuste | Valor vivo | Default imagen |
|---|---|---|---|---|
| CpuSetup | 0x1 | CPU Flex Ratio Settings | 30 (0x1E) | 20 (0x14) |
| CpuSetup | 0x17 | Power Limit 1 | 28000 (0x6D60) | 0 (0x0) |
| CpuSetup | 0x1B | Power Limit 1 Override | Enabled (1) | Disabled (0) |
| CpuSetup | 0x1C | Power Limit 1 Time Window | 28 (28) | 0 (0) |
| CpuSetup | 0x1E | Power Limit 2 | 35000 (0x88B8) | 0 (0x0) |
| CpuSetup | 0x2B | Power Limit 4 | 48000 (0xBB80) | 75000 (0x124F8) |
| CpuSetup | 0x31 | Platform PL1 Enable | Enabled (1) | Disabled (0) |
| CpuSetup | 0x32 | Platform PL1 Power | 28000 (0x6D60) | 15000 (0x3A98) |
| CpuSetup | 0x37 | Platform PL2 Enable | Enabled (1) | Disabled (0) |
| CpuSetup | 0xD6 | 1-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xD7 | 2-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xD8 | 3-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xD9 | 4-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xDA | 5-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xDB | 6-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xDC | 7-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xDD | 8-Core Turbo Ratio Limit Ratio (TRLR) Override | 41 (0x29) | 0 (0x0) |
| CpuSetup | 0xE4 |  | 1 (0x1) | 0 (0x0) |
| CpuSetup | 0x135 | OverClocking Feature | Enabled (1) | Disabled (0) |
| CpuSetup | 0x13B | Core Voltage Offset | 50 (0x32) | 0 (0x0) |
| CpuSetup | 0x13D | Offset Prefix | - (1) | + (0) |
| CpuSetup | 0x147 | Ring Voltage Offset | 50 (0x32) | 0 (0x0) |
| CpuSetup | 0x149 | Offset Prefix | - (1) | + (0) |
| MeSetup | 0x2 |  | 3 (0x3) | 0 (0x0) |
| MeSetup | 0x10 |  | 1 (0x1) | 0 (0x0) |
| MeSetup | 0x1F | PET Progress | Disabled (0) | Enabled (1) |
| MeSetupStorage | 0x7 |  | 1 (0x1) | 0 (0x0) |
| MeSetupStorage | 0x8 |  | 1 (0x1) | 0 (0x0) |
| MeSetupStorage | 0xD |  | 1 (0x1) | 0 (0x0) |
| NetworkStackVar | 0x0 | Network Stack | Enabled (1) | Disabled (0) |
| NetworkStackVar | 0x1 | IPv4 PXE Support | Enabled (1) | Disabled (0) |
| NetworkStackVar | 0x2 | IPv6 PXE Support | Enabled (1) | Disabled (0) |
| PchSetup | 0x2B | USB HS Physical Connector #3 | Disabled (0) | Enabled (1) |
| PchSetup | 0x2E | USB HS Physical Connector #6 | Disabled (0) | Enabled (1) |
| PchSetup | 0x2F | USB HS Physical Connector #7 | Disabled (0) | Enabled (1) |
| PchSetup | 0x30 | USB HS Physical Connector #8 | Disabled (0) | Enabled (1) |
| PchSetup | 0x5B | Mechanical Presence Switch | Disabled (0) | Enabled (1) |
| PchSetup | 0x101 | PCI Express Root Port 9 | Enabled (1) | Disabled (0) |
| PchSetup | 0x102 | PCI Express Root Port 10 | Enabled (1) | Disabled (0) |
| PchSetup | 0x115 | ASPM | L1 (2) | Auto (4) |
| PchSetup | 0x116 | ASPM | L1 (2) | Auto (4) |
| PchSetup | 0x117 | ASPM | L1 (2) | Auto (4) |
| PchSetup | 0x118 | ASPM | L1 (2) | Auto (4) |
| PchSetup | 0x119 | ASPM Mode | Disabled (0) | Auto (2) |
| PchSetup | 0x11A | ASPM | L1 (2) | Auto (4) |
| PchSetup | 0x2F9 | Connection Type | Slot (1) | Built-in (0) |
| PchSetup | 0x2FA | Connection Type | Slot (1) | Built-in (0) |
| PchSetup | 0x686 | Enable DCI ModPHY Power Gate | Enabled (1) | Disabled (0) |
| SaSetup | 0x3 | Memory Voltage | 1.20 Volts (1200) | Default (0) |
| SaSetup | 0xE | Memory Ratio | 20 (0x14) | 0 (0x0) |
| SaSetup | 0x10 | tCL | 19 (0x13) | 0 (0x0) |
| SaSetup | 0x11 | tCWL | 18 (0x12) | 0 (0x0) |
| SaSetup | 0x12 | tFAW | 28 (0x1C) | 0 (0x0) |
| SaSetup | 0x14 | tRAS | 43 (0x2B) | 0 (0x0) |
| SaSetup | 0x16 | tRCD/tRP | 19 (0x13) | 0 (0x0) |
| SaSetup | 0x17 | tREFI | 10400 (0x28A0) | 0 (0x0) |
| SaSetup | 0x19 | tRFC | 467 (0x1D3) | 0 (0x0) |
| SaSetup | 0x1C | tRTP | 10 (0xA) | 0 (0x0) |
| SaSetup | 0x1D | tWR | 20 (20) | Auto (0) |
| SaSetup | 0x1F | NMode | 1 (0x1) | 0 (0x0) |
| SaSetup | 0x84 | DVMT Pre-Allocated | 128M (4) | 60M (254) |
| SaSetup | 0x85 | DVMT Total Gfx Mem | MAX (3) | 256M (2) |
| SaSetup | 0xBA | Primary Display | Auto (3) | HG (4) |
| SaSetup | 0xC0 | Internal Graphics | Enabled (1) | Auto (2) |
| SaSetup | 0x100 |  | 1 (0x1) | 0 (0x0) |
| SaSetup | 0x101 | Enable VMD controller | Disabled (0) | Enabled (1) |
| SaSetup | 0x13D | Fast Boot | Disabled (0) | Enabled (1) |
| SaSetup | 0x1E6 | Uncore Voltage Offset | 50 (0x32) | 0 (0x0) |
| SaSetup | 0x1E8 | Offset Prefix | - (1) | + (0) |
| SaSetup | 0x1EE | GT Voltage Offset | 50 (0x32) | 0 (0x0) |
| SaSetup | 0x1F0 | Offset Prefix | - (1) | + (0) |
| SaSetup | 0x2CB | PME SCI | Disabled (0) | Enabled (1) |
| SaSetup | 0x2CC | PME SCI | Disabled (0) | Enabled (1) |
| SaSetup | 0x2CD | PME SCI | Disabled (0) | Enabled (1) |
| SaSetup | 0x2CE | PME SCI | Disabled (0) | Enabled (1) |
| SaSetup | 0x337 |  | 1 (0x1) | 0 (0x0) |
| SaSetup | 0x392 | Map this Root Port under VMD | Disabled (0) | Enabled (1) |
| SaSetup | 0x393 | Map this Root Port under VMD | Disabled (0) | Enabled (1) |
| SaSetup | 0x394 | Map this Root Port under VMD | Disabled (0) | Enabled (1) |
| SaSetup | 0x3EF |  | 1 (0x1) | 0 (0x0) |
| SaSetup | 0x3F0 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0x4 |  | 0 (0x0) | 1 (0x1) |
| Setup | 0x7 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0xD |  | 1 (0x1) | 0 (0x0) |
| Setup | 0x15 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0x16 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0x17 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0x19 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0x8E9 |  | 1 (0x1) | 0 (0x0) |
| Setup | 0xA3B | TPM State | Enabled (2) | Disabled (1) |
| Setup | 0xA97 | Battery Remaining Time | Enabled (1) | Disabled (0) |
| Setup | 0xAA1 | S4 S5 LAN Wake Support | Enabled (1) | Disabled (0) |