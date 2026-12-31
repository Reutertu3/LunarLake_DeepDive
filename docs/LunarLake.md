# Lunar Lake architecture

Lunar Lake is the code name of the Intel Core Ultra 200V processors for thin laptops. Intel released them on 24 September 2024 [W].
The letters in brackets refer to the [sources](#sources). **[M]** marks a value that we read on the test computer (Core Ultra 7 258V).

## Summary

| Item | Value |
|---|---|
| CPU cores | 4 P-cores (Lion Cove) and 4 LP-E cores (Skymont). One thread for each core [D] |
| Graphics | Xe2, 7 or 8 cores [W] |
| NPU | NPU 4, up to 6 compute tiles [D], 40 to 48 TOPS [W] |
| Memory | 16 or 32 GB LPDDR5X-8533 in the processor package [D]. You cannot replace it |
| Memory bus | 8 channels of 16 bit [D], thus 128 bit and 136.5 GB/s (calculated) |
| Side cache | 8 MB between the SoC parts and the memory [L] |
| Package | BGA 2833, 27.5 × 27 mm, 1.34 mm (16 GB) or 1.58 mm (32 GB) high [D] |
| Base power | 17 W (Core Ultra 9: 30 W). Maximum: 37 W [W] |
| CPUID | Family 6, model 189, stepping 1 [M] |

## Block diagram

```mermaid
flowchart TB
    subgraph PKG["Processor package, BGA 2833"]
        subgraph CT["Compute tile, TSMC N3B"]
            subgraph PC["Performance cluster"]
                P0["P-core 0<br/>L2 2.5 MB"]
                P1["P-core 1<br/>L2 2.5 MB"]
                P2["P-core 2<br/>L2 2.5 MB"]
                P3["P-core 3<br/>L2 2.5 MB"]
                L3["Ring and L3 cache, 8 or 12 MB"]
                P0 & P1 & P2 & P3 --- L3
            end
            subgraph LP["Low-power cluster, no L3"]
                E["4 LP-E cores<br/>shared L2 4 MB"]
            end
            GPU["Xe2 graphics<br/>7 or 8 cores, L2 8 MB"]
            NPU["NPU 4"]
            MD["Media engine<br/>Display engine"]
            IPU["Camera processor<br/>IPU7"]
            NOC["Fabric"]
            SC["Side cache 8 MB<br/>Memory controller"]
            L3 & E & GPU & NPU & MD & IPU --- NOC
            NOC --- SC
        end
        subgraph SOC["Platform controller tile, TSMC N6"]
            PCIE["PCIe 4.0 x4<br/>PCIe 5.0 x4"]
            USB["3 Type-C ports: USB4, Thunderbolt 4<br/>2 USB 3.2, 6 USB 2.0"]
            RF["Wi-Fi 7, Bluetooth"]
            MISC["Audio, security, sensors<br/>I2C, SPI, eSPI"]
        end
        RAM["LPDDR5X-8533<br/>2 packages, 16 or 32 GB"]
        SC --- RAM
        NOC --- PCIE & USB & RF & MISC
    end
```

The diagram shows the logical connections, not the position on the chip.

## Tiles

| Tile | Process | Area | Content |
|---|---|---|---|
| Compute | TSMC N3B | 140 mm² | CPU, graphics, NPU, camera processor, media, display, side cache, memory controller |
| Platform controller | TSMC N6 | 46 mm² | PCIe, USB, Thunderbolt, Wi-Fi, Bluetooth, audio, security |
| Base (Foveros) | Intel 22FFL | Not known | Connects the two tiles |

Process and area: [W]. The PCI list helps you to find the tile of a device: IDs 64xx (revision 04) are in the compute tile, and
IDs A8xx (revision 10) are in the platform controller tile. This is our conclusion from [D] and [M].

## CPU cores

| Item | P-core (Lion Cove) | LP-E core (Skymont) |
|---|---|---|
| CPU number in Linux [M] | 0 to 3 | 4 to 7 |
| Instructions decoded in each cycle | 8 [L] | 9 (3 × 3) [S] |
| Instructions renamed in each cycle | 8 [L] | 8 [S] |
| Reorder buffer | About 12.5 % larger than Redwood Cove [L] | 416 entries [S] |
| Execution ports | 18 [L] | 8 integer ports, 4 vector pipes of 128 bit, 7 address units [S] |
| L0 data cache | 48 KB, 4 cycles [D, L] | None |
| L1 data cache | 192 KB, 9 cycles [D, L] | 32 KB, 4 cycles [D, S] |
| L1 instruction cache | 64 KB [D] | 64 KB [D] |
| L2 cache | 2.5 MB for each core, 17 cycles [D, A] | 4 MB for the cluster, 19 cycles [D, S] |
| L3 cache | Up to 3 MB for each core, 52 cycles [D, A] | None [D] |
| Side cache | About 30 ns [L] | 59.5 ns or more [S] |
| Memory | 112 to 131 ns [L] | 133 to 170 ns [S] |

- The two core types have the same instructions: AVX2, AVX-VNNI, AES and SHA. There is no AVX-512 and no AMX [M].
- The LP-E cores are not on the ring of the P-cores. Thus they can work while the P-cores and the L3 cache sleep.
- Intel states 14 % more performance per clock than Redwood Cove for the P-cores [W].

## Graphics, NPU and camera

| Part | Data |
|---|---|
| Graphics | Xe2, up to 8 cores with 8 vector engines each [W]. 8 ray tracing units, 8 MB L2 cache, 67 TOPS [C] |
| Video decode | H.266/VVC, AV1, H.265, VP9: 8K at 60 Hz. H.264: 4K at 60 Hz [D] |
| Video encode | H.265: 8K at 60 Hz. AV1: 8K at 30 Hz. H.264: 4K at 60 Hz [D] |
| Display | 3 display pipes, 2 of them with low power. eDP 1.5, DisplayPort 2.1, HDMI 2.1. Maximum: 8K at 60 Hz with compression [D] |
| NPU 4 | 6 tiles, each with its own memory and two 512-bit DSPs [D]. 12K multipliers, 1.95 GHz, 48 TOPS [C] |
| Camera | IPU7, up to 4 cameras, 12 data lanes MIPI CSI-2 [D] |

## Input and output

| Interface | Data [D] |
|---|---|
| PCIe | 4 lanes PCIe 4.0 (root ports 1 to 4) and 4 lanes PCIe 5.0 (root ports 5 and 6). Not more than 6 ports |
| Type-C | 3 ports: USB4 with 40 Gbit/s, Thunderbolt, DisplayPort, USB 3.2 |
| USB | 2 ports USB 3.2 with 10 Gbit/s, 6 ports USB 2.0 |
| Wi-Fi and Bluetooth | The processor contains the controller. A small radio module (for example BE201, Wi-Fi 7) is necessary |
| Ethernet | 1 Gbit/s, optional |
| Audio | HD Audio, SoundWire, digital microphones |
| Small devices | I2C, I3C, SPI, UART, eSPI, sensor hub, touch controller |

A laptop manufacturer can use fewer ports. On the test computer, the SSD is on root port 5 (PCIe 5.0 x4) [M].

## Variants

All variants have 4 P-cores and 4 LP-E cores. The last digit gives the memory: 8 is 32 GB and 6 is 16 GB [W].

| Core Ultra | P-core base | P-core turbo | LP-E turbo | L3 | Graphics | Graphics clock | NPU | Memory | Base power | Power range |
|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| **9** [288V](https://ark.intel.com/content/www/us/en/ark/products/240961/intel-core-ultra-9-processor-288v-12m-cache-up-to-5-10-ghz.html) | 3.3 GHz | 5.1 GHz | 3.7 GHz | 12 MB | Arc 140V, 8 cores | 2.05 GHz | 48 TOPS | 32 GB | 30 W | 17–37 W |
| **7** [268V](https://ark.intel.com/content/www/us/en/ark/products/240958/intel-core-ultra-7-processor-268v-12m-cache-up-to-5-00-ghz.html) | 2.2 GHz | 5.0 GHz | 3.7 GHz | 12 MB | Arc 140V, 8 cores | 2.0 GHz | 48 TOPS | 32 GB | 17 W | 8–37 W |
| **7** [266V](https://ark.intel.com/content/www/us/en/ark/products/240956/intel-core-ultra-7-processor-266v-12m-cache-up-to-5-00-ghz.html) | 2.2 GHz | 5.0 GHz | 3.7 GHz | 12 MB | Arc 140V, 8 cores | 2.0 GHz | 48 TOPS | 16 GB | 17 W | 8–37 W |
| **7** [258V](https://ark.intel.com/content/www/us/en/ark/products/240957/intel-core-ultra-7-processor-258v-12m-cache-up-to-4-80-ghz.html) | 2.2 GHz | 4.8 GHz | 3.7 GHz | 12 MB | Arc 140V, 8 cores | 1.95 GHz | 47 TOPS | 32 GB | 17 W | 8–37 W |
| **7** [256V](https://ark.intel.com/content/www/us/en/ark/products/240954/intel-core-ultra-7-processor-256v-12m-cache-up-to-4-80-ghz.html) | 2.2 GHz | 4.8 GHz | 3.7 GHz | 12 MB | Arc 140V, 8 cores | 1.95 GHz | 47 TOPS | 16 GB | 17 W | 8–37 W |
| **5** [238V](https://ark.intel.com/content/www/us/en/ark/products/240951/intel-core-ultra-5-processor-238v-8m-cache-up-to-4-70-ghz.html) | 2.1 GHz | 4.7 GHz | 3.5 GHz | 8 MB | Arc 130V, 7 cores | 1.85 GHz | 40 TOPS | 32 GB | 17 W | 8–37 W |
| **5** [236V](https://ark.intel.com/content/www/us/en/ark/products/240959/intel-core-ultra-5-processor-236v-8m-cache-up-to-4-70-ghz.html) | 2.1 GHz | 4.7 GHz | 3.5 GHz | 8 MB | Arc 130V, 7 cores | 1.85 GHz | 40 TOPS | 16 GB | 17 W | 8–37 W |
| **5** [228V](https://ark.intel.com/content/www/us/en/ark/products/240955/intel-core-ultra-5-processor-228v-8m-cache-up-to-4-50-ghz.html) | 2.1 GHz | 4.5 GHz | 3.5 GHz | 8 MB | Arc 130V, 7 cores | 1.85 GHz | 40 TOPS | 32 GB | 17 W | 8–37 W |
| **5** [226V](https://ark.intel.com/content/www/us/en/ark/products/240960/intel-core-ultra-5-processor-226v-8m-cache-up-to-4-50-ghz.html) | 2.1 GHz | 4.5 GHz | 3.5 GHz | 8 MB | Arc 130V, 7 cores | 1.85 GHz | 40 TOPS | 16 GB | 17 W | 8–37 W |

The table data is from [W]. The links go to the Intel page of each variant. The 258V values agree with [M].

## Power management

| Function | Data |
|---|---|
| Package idle states | C2: P-cores off. C6: all cores and graphics off. C10: more parts off [D] |
| Display and PC10 | The package can reach C10 while the display is on, also without panel self-refresh, up to 5120 × 3200 at 60 Hz [D] |
| Platform sleep states | S0i2.0, S0i2.1 and S0i2.2. S0i2.2 is the deepest [M] |
| System sleep | `s2idle` (Modern Standby). The test computer has no S3 [M] |
| Condition for Modern Standby | The devices must be in RTD3 (power removed) or disabled [D]. The PCIe controllers support RTD3 [D]. Refer to the [SSD problem](findings.md#sleep-s2idle) |
| Memory clocks | 2400, 4800, 6400 and 8533 MT/s. The hardware changes the clock with the load [D] |
| Voltage rails | P-cores, LP-E cores, LP-E L2 cache, graphics, SoC, memory [D] |
| Internal regulators (DLVR) | They remove the power of cores and SoC parts [D] |

For the measurements, refer to [Findings](findings.md). For the registers, refer to [Registers](registers.md).

## Linux drivers

On the test computer, Linux 7.4 [M]:

| Part | Driver |
|---|---|
| Graphics, media, display | `xe` |
| NPU | `intel_vpu` |
| Wi-Fi, Bluetooth | `iwlwifi`, `btintel_pcie` |
| Audio | `sof-audio-pci-intel-lnl` |
| Thunderbolt, USB | `thunderbolt`, `xhci_hcd` |
| Telemetry, sleep states | `intel_vsec`, `intel_pmc_core` |
| Thermal control | `proc_thermal_pci` |
| Clock selection, idle states | `intel_pstate`, `intel_idle` |

## Differences between the sources

- **Process:** the datasheet text says "Intel 4 process and N3B". The other sources give TSMC N6 for the platform controller tile.
- **PL2:** the datasheet recommends 25 W for Core Ultra 7. The maximum turbo power is 37 W. The test computer uses 37 W [M].
- **LP-E instruction cache:** the datasheet gives 16 ways. The CPU reports 8 ways [M].
- **Side cache:** the public datasheet does not describe it. The size is from [L].

## Sources

- **[D]** [Intel Core Ultra 200V Series Processors, Datasheet Volume 1 of 2](https://cdrdv2-public.intel.com/829568/829568-004.pdf), document 829568, revision 004, May 2025
- **[W]** [Wikipedia: Lunar Lake](https://en.wikipedia.org/wiki/Lunar_Lake), with links to the Intel product pages
- **[L]** [Chips and Cheese: Lion Cove](https://chipsandcheese.com/p/lion-cove-intels-p-core-roars), measured on a 258V
- **[S]** [Chips and Cheese: Skymont](https://chipsandcheese.com/p/skymont-intels-e-cores-reach-for-the-sky), measured on a 258V
- **[A]** [Chips and Cheese: Arrow Lake at the system level](https://old.chipsandcheese.com/2024/12/04/examining-intels-arrow-lake-at-the-system-level/), with a table for the 258V
- **[C]** [Wccftech: Lunar Lake architecture](https://wccftech.com/intel-lunar-lake-cpu-architecture-deep-dive-lion-cove-skymont-double-digit-ipc-new-thread-director/), report of the Intel presentation
- **[M]** Measured or read on the test computer
