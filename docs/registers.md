# Registers

A read-only scan found **752 registers** on one Core Ultra 7 258V (BIOS 1.17).

| Registers | Number |
|---|---:|
| Named in the [Linux list](https://github.com/torvalds/linux/blob/master/arch/x86/include/asm/msr-index.h) | 214 |
| Part of a known group | 333 |
| No name in the Linux list | 193 |

- **Values** are hexadecimal. "P / LP-E" gives the values of a P-core and an LP-E core, if they are different.
- **Read one register:** `sudo lnl-lab msr 1b0`. The Registers page of Lunar Lake Monitor shows the important registers.
- **Scan range:** MSR 0x0 to 0x19FF and 0xC0000080 to 0xC000010F. Not read: 0x4E and 0x4F (serial number), 0x800 to 0x8FF
  (interrupt controller), memory-mapped registers and PCI configuration.

> [!WARNING]
> Do not write to a register that is not in the first table. An incorrect value can stop or damage the computer.

## Power and performance

"Tool" is the name of the setting in `lnl-lab set`. Results: refer to [Findings](findings.md).

| MSR | Function | Value | Meaning | Tool and result |
|---|---|---|---|---|
| 0x1B0 | Energy performance bias (EPB) | 8 | Default: 6 | `epb`. **Use 8** |
| 0x774 | Hardware P-state request | FF003705 / FF002504 | Performance units 5 to 55 / 4 to 37, EPP 255 | `epp`, `maxperf`. EPP 255 gives the most work per joule |
| 0x771 | Hardware P-state capabilities | 1121A37 / 10F1625 | Highest 55 / 37, guaranteed 26 / 22, efficient 18 / 15 | Read-only. The efficient value changes |
| 0x772 | Hardware P-state request, package | 8000FF01 | Limits for all cores | Not tested |
| 0x770, 0x777 | Hardware P-states on, and their status | 1, 0 | The hardware selects the clock | Not tested |
| 0x773 | Hardware P-state interrupts | 5 | Two notifications on | `hwpint`. No improvement |
| 0x1FC | Power control | E4005B | Bit 1: C1E on. Bit 20: race to halt on (0) | `rthoff`. Race to halt off is worse |
| 0xE2 | Package C-state control | 74008008 | Limit C10, locked. Bits 26 and 28: C1 demotion on. Bits 29 and 30: package demotion on | `c1demo`, `pkgdemo`. No improvement |
| 0xE4 | C-state entry through I/O ports | 51814 | Address of the I/O port | Not tested |
| 0x610 | Package power limits | 812800DD8128 | PL1 37 W, PL2 37 W, not locked | `pl1`, `pl2`. A lower limit increases work per joule |
| 0x65C | Platform power limits | 840000DD8400 | 128 W and 128 W, not locked | Not tested |
| 0x601 | Peak power limit (PL4) | 2F8 | 95 W, not locked | Not tested |
| 0x614 | Package power information | 88 | Base power 17 W | Read-only |
| 0x606 | Power units | A0E03 | Scale of the power and energy registers | Read-only |
| 0x620 | Fabric clock limits | 42E | 0.4 to 4.6 GHz | `uncore`. No energy saving |
| 0x621 | Fabric clock now | changes | Bits 0 to 6: ratio | Read-only |
| 0x1AD, 0x1AE | P-core turbo clocks | 2A2A2A2A2A2D3030 | 4.8 GHz for 1 or 2 cores, 4.5 GHz for 3, 4.2 GHz for more | Not tested |
| 0x650, 0x651 | LP-E core turbo clocks | 2525252525252525 | 3.7 GHz | Not tested |
| 0x648 to 0x64C | Configurable base power | 16, 100040, 2100F0, 0, 15 | Base ratio 2.2 GHz and two other levels | Not tested |
| 0x1A2 | Temperature target | 640000 | 100 °C, no offset | Not tested. An offset decreases heat and speed |
| 0x19C, 0x1B1 | Core and package temperature | changes | Distance to the limit | Read-only |
| 0x1B2 | Package thermal interrupts | 2000003 | Bit 25: scheduler hints (HFI) on | `hfi`. No improvement |
| 0x198 | Performance now | changes | Ratio and core voltage | Read-only |
| 0x64F, 0x6B0, 0x6B1 | Reasons for a performance limit: cores, graphics, fabric | changes | Low half: now. High half: history | Read-only |
| 0x1A4 | Prefetcher control | 0 / 84 | Different bits on the two core types | Not tested |
| 0x1AA | Power management, various | 30C2 | Bits not decoded | Not tested |
| 0xCE | Platform information | 804043DF0812100 | Ratio limits and features | Read-only |
| 0x10A | Security features of the CPU | DF9FD6B | Kernel protection uses it | Read-only |

## Voltage

Refer to [Undervolting](undervolt.md). No register permits an undervolt on the test computer.

| MSR | Function | Value | Meaning |
|---|---|---|---|
| 0x150 | Voltage mailbox | 0 | All five planes answer 0 to the capability question. The CPU ignores an offset |
| 0x194 | Overclocking lock | 110000 | Bit 20: locked until reset |
| 0x195 | Overclocking status | 6 | Bit 1: undervolt protection on. Read-only |
| 0x603 | **No public definition** | 36000000363636 | Probably voltage regulator settings. Constant in 236 reads at different loads. **Do not write** |

## Counters

| MSR | Counter |
|---|---|
| 0x60D, 0x632 | Package time in C2 and C10. 0x3F9: C6 |
| 0x630, 0x631 | Package time in C8 and C9. Always 0: this CPU does not use these states |
| 0x3FD, 0x3FE, 0x660 | Core time in C6, C7 and C1 |
| 0x664 | Time of the LP-E cluster in C6 |
| 0x658 to 0x65B | Package active time: cores, any core, graphics, both |
| 0x611, 0x639, 0x641, 0x619 | Energy: package, cores, graphics, memory |
| 0x64D | Energy: platform |
| 0x34 | Number of system management interrupts |

## No public definition, near the power registers

Their functions are not known. The scan found no useful change.

| MSR | Value | Note |
|---|---|---|
| 0x603 | 36000000363636 | Refer to Voltage |
| 0x61D | changes | Counter |
| 0x622 | 1 | Next to the fabric registers |
| 0x65F | 1 | Next to the platform power limits |
| 0x607, 0x608, 0x609, 0x615, 0x623, 0x636, 0x65E, 0x6E1, 0x790, 0x7A3 | 0 | |

## Other registers without a name

193 more registers have no name in the Linux list. Some of them have a name in Intel documents. They are not examined one by one.
This document does not show their values, because a value can contain a memory address or an identification of the CPU.

| Group | MSR |
|---|---|
| Not zero, same value on both core types | 0x6, 0x22–0x25, 0x35, 0xA0, 0xAE, 0x110, 0x13A, 0x13C, 0x151, 0x1A1, 0x1C6, 0x1F0, 0x1F2–0x1F3, 0x1F5, 0x1FB, 0x2A0, 0x302, 0x304, 0x392, 0x4E0, 0x4E2, 0x4EA, 0x561, 0x9F1, 0xC80, 0xE1F–0xE20, 0x1879–0x187A, 0x1890–0x189F, 0x18F1–0x18F3, 0xC0000084 |
| Not zero, different on the two core types | 0x38, 0x53–0x54, 0xCA, 0x124–0x125, 0x2E7, 0x4CA, 0x540, 0xC87, 0x1320–0x1327 |
| Zero | 0x2E–0x2F, 0x6B, 0x7C, 0x80, 0x9F, 0xA5, 0xA7, 0xAF, 0xBC, 0xC9, 0x102–0x104, 0x118, 0x11F, 0x1A8, 0x1AB, 0x1E0, 0x1E3, 0x1E6, 0x1F1, 0x2C0–0x2C1, 0x2E0, 0x305, 0x396, 0x4C9, 0x4E3, 0x4E8, 0x503, 0x541, 0x607–0x609, 0x615, 0x623, 0x636, 0x65E, 0x6E1, 0x775–0x776, 0x790, 0x7A3, 0x985–0x98A, 0x9FC, 0xA0F, 0xC85, 0xC88–0xC89, 0xE00–0xE01, 0xE21–0xE2F, 0x14CD, 0x17D2, 0x17D4, 0x17DA, 0x1800–0x180F, 0x1820–0x1823, 0x1830–0x1833, 0x1840, 0x1850–0x1853, 0x1860, 0x1870–0x1871, 0x1878, 0x18A0–0x18A3, 0x18B0–0x18B3, 0x18D0–0x18D3, 0x18F0 |

333 registers are part of a known group:

| Group | MSR |
|---|---|
| Performance counters | 0xC3–0xC8, 0x4C2–0x4C8 |
| Performance counter events | 0x18B–0x18F |
| Memory type ranges | 0x210–0x213 |
| Machine check control | 0x281–0x29F |
| Fixed performance counters | 0x30D–0x30F |
| Machine check banks | 0x405–0x407, 0x409–0x40B, 0x40D–0x40F, 0x411–0x413, 0x415–0x417, 0x419–0x41F, 0x421–0x422, 0x425–0x426, 0x429–0x42B, 0x42D–0x42F, 0x431–0x433, 0x435–0x47F |
| Virtualization capabilities | 0x493 |
| L3 cache allocation | 0xC91–0xC9F |
| L2 cache allocation | 0xD11–0xD1F |
| Last branch records | 0x1201–0x121F, 0x1501–0x151F, 0x1601–0x161F |
| Performance counters, new layout | 0x1904–0x1905, 0x1907–0x1921, 0x1924–0x1925, 0x1984, 0x1986–0x1988, 0x198B–0x198C, 0x1990, 0x1993–0x1994, 0x1997–0x1998, 0x199B |

## Telemetry regions (Intel PMT)

These are memory regions, not MSRs. Lunar Lake Monitor and `tools/decode.py` read them.

| GUID | Size in bytes | Content |
|---|---|---|
| 0x3072005 | 3352 | [Public definition](../tools/pmt/lnla0_0r5_aggregator.xml): voltages, clocks, counters |
| 0x3072105 | 744 | [Public definition](../tools/pmt/lnla0_1r5_aggregator.xml): what prevents deep idle, what wakes the SoC |
| 0x11646436 | 1060 | No definition. Repeats the PC10 counter 16 times |
| 0x15099748 | 1116 | No definition |
| 0x4772882 | 292 | No definition |
| 0x12057328 | 212 | No definition |
| 0x15146849 | 200 | No definition |
| 0x12437394 | 80 | No definition |
| 0x12098710 | 48 | No definition |

## All registers with a name in the Linux list

The list contains names of older CPUs. A name can have a different meaning on Lunar Lake.

<details><summary>214 registers</summary>

| MSR | Name |
|---|---|
| 0x0 | `MSR_IA32_P5_MC_ADDR` |
| 0x1 | `MSR_IA32_P5_MC_TYPE` |
| 0x10 | `MSR_IA32_TSC` |
| 0x17 | `MSR_IA32_PLATFORM_ID` |
| 0x1B | `MSR_IA32_APICBASE` |
| 0x20 | `MSR_KNC_PERFCTR0` |
| 0x21 | `MSR_KNC_PERFCTR1` |
| 0x2A | `MSR_IA32_EBL_CR_POWERON` |
| 0x33 | `MSR_TEST_CTRL` |
| 0x34 | `MSR_SMI_COUNT` |
| 0x3A | `MSR_IA32_FEAT_CTL` |
| 0x3B | `MSR_IA32_TSC_ADJUST` |
| 0x48 | `MSR_IA32_SPEC_CTRL` |
| 0x7B | `MSR_IA32_MCU_ENUMERATION` |
| 0x8B | `MSR_IA32_UCODE_REV` |
| 0x9B | `MSR_IA32_SMM_MONITOR_CTL` |
| 0xBD | `MSR_IA32_XAPIC_DISABLE_STATUS` |
| 0xC1 | `MSR_IA32_PERFCTR0` |
| 0xC2 | `MSR_IA32_PERFCTR1` |
| 0xCD | `MSR_FSB_FREQ` |
| 0xCE | `MSR_PLATFORM_INFO` |
| 0xCF | `MSR_IA32_CORE_CAPS` |
| 0xE1 | `MSR_IA32_UMWAIT_CONTROL` |
| 0xE2 | `MSR_PKG_CST_CONFIG_CONTROL` |
| 0xE7 | `MSR_IA32_MPERF` |
| 0xE8 | `MSR_IA32_APERF` |
| 0xFE | `MSR_MTRRcap` |
| 0x10A | `MSR_IA32_ARCH_CAPABILITIES` |
| 0x140 | `MSR_MISC_FEATURES_ENABLES` |
| 0x174 | `MSR_IA32_SYSENTER_CS` |
| 0x175 | `MSR_IA32_SYSENTER_ESP` |
| 0x176 | `MSR_IA32_SYSENTER_EIP` |
| 0x179 | `MSR_IA32_MCG_CAP` |
| 0x17A | `MSR_IA32_MCG_STATUS` |
| 0x17F | `MSR_ERROR_CONTROL` |
| 0x186 | `MSR_IA32_MCG_EBP` |
| 0x187 | `MSR_IA32_MCG_ESP` |
| 0x188 | `MSR_IA32_MCG_EFLAGS` |
| 0x189 | `MSR_IA32_MCG_EIP` |
| 0x18A | `MSR_IA32_MCG_RESERVED` |
| 0x198 | `MSR_IA32_PERF_STATUS` |
| 0x199 | `MSR_IA32_PERF_CTL` |
| 0x19A | `MSR_IA32_THERM_CONTROL` |
| 0x19B | `MSR_IA32_THERM_INTERRUPT` |
| 0x19C | `MSR_IA32_THERM_STATUS` |
| 0x19D | `MSR_THERM2_CTL` |
| 0x1A0 | `MSR_IA32_MISC_ENABLE` |
| 0x1A2 | `MSR_IA32_TEMPERATURE_TARGET` |
| 0x1A4 | `MSR_MISC_FEATURE_CONTROL` |
| 0x1A6 | `MSR_OFFCORE_RSP_0` |
| 0x1A7 | `MSR_OFFCORE_RSP_1` |
| 0x1AA | `MSR_MISC_PWR_MGMT` |
| 0x1AD | `MSR_TURBO_RATIO_LIMIT` |
| 0x1AE | `MSR_TURBO_RATIO_LIMIT1` |
| 0x1B0 | `MSR_IA32_ENERGY_PERF_BIAS` |
| 0x1B1 | `MSR_IA32_PACKAGE_THERM_STATUS` |
| 0x1B2 | `MSR_IA32_PACKAGE_THERM_INTERRUPT` |
| 0x1D9 | `MSR_IA32_DEBUGCTLMSR` |
| 0x1DD | `MSR_IA32_LASTINTFROMIP` |
| 0x1DE | `MSR_IA32_LASTINTTOIP` |
| 0x1FC | `MSR_IA32_POWER_CTL` |
| 0x250 | `MSR_MTRRfix64K_00000` |
| 0x258 | `MSR_MTRRfix16K_80000` |
| 0x259 | `MSR_MTRRfix16K_A0000` |
| 0x268 | `MSR_MTRRfix4K_C0000` |
| 0x269 | `MSR_MTRRfix4K_C8000` |
| 0x26A | `MSR_MTRRfix4K_D0000` |
| 0x26B | `MSR_MTRRfix4K_D8000` |
| 0x26C | `MSR_MTRRfix4K_E0000` |
| 0x26D | `MSR_MTRRfix4K_E8000` |
| 0x26E | `MSR_MTRRfix4K_F0000` |
| 0x26F | `MSR_MTRRfix4K_F8000` |
| 0x277 | `MSR_IA32_CR_PAT` |
| 0x280 | `MSR_IA32_MC0_CTL2` |
| 0x2D9 | `MSR_INTEGRITY_CAPS` |
| 0x2FF | `MSR_MTRRdefType` |
| 0x309 | `MSR_CORE_PERF_FIXED_CTR0` |
| 0x30A | `MSR_CORE_PERF_FIXED_CTR1` |
| 0x30B | `MSR_CORE_PERF_FIXED_CTR2` |
| 0x30C | `MSR_CORE_PERF_FIXED_CTR3` |
| 0x329 | `MSR_PERF_METRICS` |
| 0x345 | `MSR_IA32_PERF_CAPABILITIES` |
| 0x38D | `MSR_CORE_PERF_FIXED_CTR_CTRL` |
| 0x38E | `MSR_CORE_PERF_GLOBAL_STATUS` |
| 0x38F | `MSR_CORE_PERF_GLOBAL_CTRL` |
| 0x390 | `MSR_CORE_PERF_GLOBAL_OVF_CTRL` |
| 0x391 | `MSR_CORE_PERF_GLOBAL_STATUS_SET` |
| 0x3F1 | `MSR_IA32_PEBS_ENABLE` |
| 0x3F2 | `MSR_PEBS_DATA_CFG` |
| 0x3F6 | `MSR_PEBS_LD_LAT_THRESHOLD` |
| 0x3F7 | `MSR_PEBS_FRONTEND` |
| 0x3F8 | `MSR_PKG_C3_RESIDENCY` |
| 0x3F9 | `MSR_PKG_C6_RESIDENCY` |
| 0x3FA | `MSR_ATOM_PKG_C6_RESIDENCY` |
| 0x3FC | `MSR_CORE_C3_RESIDENCY` |
| 0x3FD | `MSR_CORE_C6_RESIDENCY` |
| 0x3FE | `MSR_CORE_C7_RESIDENCY` |
| 0x401 | `MSR_IA32_MC0_STATUS` |
| 0x402 | `MSR_IA32_MC0_ADDR` |
| 0x403 | `MSR_IA32_MC0_MISC` |
| 0x480 | `MSR_IA32_VMX_BASIC` |
| 0x481 | `MSR_IA32_VMX_PINBASED_CTLS` |
| 0x482 | `MSR_IA32_VMX_PROCBASED_CTLS` |
| 0x483 | `MSR_IA32_VMX_EXIT_CTLS` |
| 0x484 | `MSR_IA32_VMX_ENTRY_CTLS` |
| 0x485 | `MSR_IA32_VMX_MISC` |
| 0x486 | `MSR_IA32_VMX_CR0_FIXED0` |
| 0x487 | `MSR_IA32_VMX_CR0_FIXED1` |
| 0x488 | `MSR_IA32_VMX_CR4_FIXED0` |
| 0x489 | `MSR_IA32_VMX_CR4_FIXED1` |
| 0x48A | `MSR_IA32_VMX_VMCS_ENUM` |
| 0x48B | `MSR_IA32_VMX_PROCBASED_CTLS2` |
| 0x48C | `MSR_IA32_VMX_EPT_VPID_CAP` |
| 0x48D | `MSR_IA32_VMX_TRUE_PINBASED_CTLS` |
| 0x48E | `MSR_IA32_VMX_TRUE_PROCBASED_CTLS` |
| 0x48F | `MSR_IA32_VMX_TRUE_EXIT_CTLS` |
| 0x490 | `MSR_IA32_VMX_TRUE_ENTRY_CTLS` |
| 0x491 | `MSR_IA32_VMX_VMFUNC` |
| 0x492 | `MSR_IA32_VMX_PROCBASED_CTLS3` |
| 0x4C1 | `MSR_IA32_PMC0` |
| 0x560 | `MSR_IA32_RTIT_OUTPUT_BASE` |
| 0x570 | `MSR_IA32_RTIT_CTL` |
| 0x571 | `MSR_IA32_RTIT_STATUS` |
| 0x572 | `MSR_IA32_RTIT_CR3_MATCH` |
| 0x580 | `MSR_IA32_RTIT_ADDR0_A` |
| 0x581 | `MSR_IA32_RTIT_ADDR0_B` |
| 0x582 | `MSR_IA32_RTIT_ADDR1_A` |
| 0x583 | `MSR_IA32_RTIT_ADDR1_B` |
| 0x600 | `MSR_IA32_DS_AREA` |
| 0x601 | `MSR_VR_CURRENT_CONFIG` |
| 0x606 | `MSR_RAPL_POWER_UNIT` |
| 0x60A | `MSR_PKGC3_IRTL` |
| 0x60B | `MSR_PKGC6_IRTL` |
| 0x60C | `MSR_PKGC7_IRTL` |
| 0x60D | `MSR_PKG_C2_RESIDENCY` |
| 0x610 | `MSR_PKG_POWER_LIMIT` |
| 0x611 | `MSR_PKG_ENERGY_STATUS` |
| 0x613 | `MSR_PKG_PERF_STATUS` |
| 0x614 | `MSR_PKG_POWER_INFO` |
| 0x618 | `MSR_DRAM_POWER_LIMIT` |
| 0x619 | `MSR_DRAM_ENERGY_STATUS` |
| 0x61B | `MSR_DRAM_PERF_STATUS` |
| 0x630 | `MSR_PKG_C8_RESIDENCY` |
| 0x631 | `MSR_PKG_C9_RESIDENCY` |
| 0x632 | `MSR_PKG_C10_RESIDENCY` |
| 0x633 | `MSR_PKGC8_IRTL` |
| 0x634 | `MSR_PKGC9_IRTL` |
| 0x635 | `MSR_PKGC10_IRTL` |
| 0x638 | `MSR_PP0_POWER_LIMIT` |
| 0x639 | `MSR_PP0_ENERGY_STATUS` |
| 0x63A | `MSR_PP0_POLICY` |
| 0x640 | `MSR_PP1_POWER_LIMIT` |
| 0x641 | `MSR_PP1_ENERGY_STATUS` |
| 0x642 | `MSR_PP1_POLICY` |
| 0x648 | `MSR_CONFIG_TDP_NOMINAL` |
| 0x649 | `MSR_CONFIG_TDP_LEVEL_1` |
| 0x64A | `MSR_CONFIG_TDP_LEVEL_2` |
| 0x64B | `MSR_CONFIG_TDP_CONTROL` |
| 0x64C | `MSR_TURBO_ACTIVATION_RATIO` |
| 0x64D | `MSR_PLATFORM_ENERGY_STATUS` |
| 0x64E | `MSR_PPERF` |
| 0x64F | `MSR_PERF_LIMIT_REASONS` |
| 0x650 | `MSR_SECONDARY_TURBO_RATIO_LIMIT` |
| 0x658 | `MSR_PKG_WEIGHTED_CORE_C0_RES` |
| 0x659 | `MSR_PKG_ANY_CORE_C0_RES` |
| 0x65A | `MSR_PKG_ANY_GFXE_C0_RES` |
| 0x65B | `MSR_PKG_BOTH_CORE_GFXE_C0_RES` |
| 0x660 | `MSR_CORE_C1_RES` |
| 0x664 | `MSR_MODULE_C6_RES_MS` |
| 0x680 | `MSR_LBR_NHM_FROM` |
| 0x6A0 | `MSR_IA32_U_CET` |
| 0x6A2 | `MSR_IA32_S_CET` |
| 0x6A4 | `MSR_IA32_PL0_SSP` |
| 0x6A5 | `MSR_IA32_PL1_SSP` |
| 0x6A6 | `MSR_IA32_PL2_SSP` |
| 0x6A7 | `MSR_IA32_PL3_SSP` |
| 0x6A8 | `MSR_IA32_INT_SSP_TAB` |
| 0x6B0 | `MSR_GFX_PERF_LIMIT_REASONS` |
| 0x6B1 | `MSR_RING_PERF_LIMIT_REASONS` |
| 0x6E0 | `MSR_IA32_TSC_DEADLINE` |
| 0x770 | `MSR_PM_ENABLE` |
| 0x771 | `MSR_HWP_CAPABILITIES` |
| 0x772 | `MSR_HWP_REQUEST_PKG` |
| 0x773 | `MSR_HWP_INTERRUPT` |
| 0x774 | `MSR_HWP_REQUEST` |
| 0x777 | `MSR_HWP_STATUS` |
| 0xC82 | `MSR_IA32_L2_QOS_CFG` |
| 0xC8F | `MSR_IA32_PQR_ASSOC` |
| 0xC90 | `MSR_IA32_L3_CBM_BASE` |
| 0xD10 | `MSR_IA32_L2_CBM_BASE` |
| 0xDA0 | `MSR_IA32_XSS` |
| 0x1200 | `MSR_ARCH_LBR_INFO_0` |
| 0x1328 | `MSR_SNOOP_RSP_0` |
| 0x1329 | `MSR_SNOOP_RSP_1` |
| 0x14CE | `MSR_ARCH_LBR_CTL` |
| 0x14CF | `MSR_ARCH_LBR_DEPTH` |
| 0x1500 | `MSR_ARCH_LBR_FROM_0` |
| 0x1600 | `MSR_ARCH_LBR_TO_0` |
| 0x17D0 | `MSR_IA32_HW_FEEDBACK_PTR` |
| 0x17D1 | `MSR_IA32_HW_FEEDBACK_CONFIG` |
| 0x1900 | `MSR_IA32_PMC_V6_GP0_CTR` |
| 0x1901 | `MSR_IA32_PMC_V6_GP0_CFG_A` |
| 0x1903 | `MSR_IA32_PMC_V6_GP0_CFG_C` |
| 0x1980 | `MSR_IA32_PMC_V6_FX0_CTR` |
| 0x1982 | `MSR_IA32_PMC_V6_FX0_CFG_B` |
| 0x1983 | `MSR_IA32_PMC_V6_FX0_CFG_C` |
| 0xC0000080 | `MSR_EFER` |
| 0xC0000081 | `MSR_STAR` |
| 0xC0000082 | `MSR_LSTAR` |
| 0xC0000083 | `MSR_CSTAR` |
| 0xC0000100 | `MSR_FS_BASE` |
| 0xC0000101 | `MSR_GS_BASE` |
| 0xC0000102 | `MSR_KERNEL_GS_BASE` |
| 0xC0000103 | `MSR_TSC_AUX` |

</details>
