# ThinkPad T14s Gen 6 (Intel): high battery use in sleep, no power switch for the SSD port in the firmware

In Modern Standby (s2idle) on Linux, this ThinkPad uses **0.72 W (1.3 % of the battery per hour)**. The SoC is in its deepest state (S0i2.2)
for the full time. The firmware tells the system to shut the SSD down, but supplies no method to remove its power.
If Linux ignores this request, the computer uses only **0.26 W (−64 %)**.

| Setting (30-minute runs, battery) | All runs | Mean |
|---|---|---|
| Default (`StorageD3Enable` used) | 0.74 / 0.72 / 0.72 / 0.70 / 0.74 W | 0.72 W |
| `nvme.noacpi=1` (`StorageD3Enable` ignored) | 0.24 / 0.28 W | 0.26 W |

All runs had 99.9 % hardware sleep and 100 % S0i2.2. The sensor has steps of 10 mWh (0.02 W). Wi-Fi was off in the second and third default runs.

## Request

Please make one of these changes in a BIOS update:

- **Preferred:** add the runtime D3 power resource (`_PR0`, `_PR3`) for `RP05`, with the correct power and reset pins. The SSD can then go into D3cold.
- **Alternative:** do not set `StorageD3Enable` for a port without a power resource. The SSD then uses its own low-power state.

## Computer

| Item | Value |
|---|---|
| Model | ThinkPad T14s Gen 6 (Intel), machine type 21QY, Core Ultra 7 258V |
| BIOS, embedded controller | N4IET31W (1.17), 18 August 2026. EC 1.12 |
| SSD | Lexar NM790 2 TB (not the original SSD), PCIe port 00:1c.4 |
| System | Arch Linux, kernel 7.4.0 (CachyOS) |

## Cause in the ACPI tables

1. **DSDT:** `\_SB.PC00.RP05.PXSX` returns `StorageD3Enable` = 1 in `_DSD`, because `STD3` is not zero.
2. **SSDT `LnlM_Rvp`:** it supplies the runtime D3 power resources (`PXP`, `_PR0`, `_PR3`) only for `RP02` and `RP04`. This computer shows only `RP01` and `RP05`.
3. **`RP05`:** it has no `_PR0`, no `_PR3` and no power resource. Its `_PS0` and `_PS3` call `PPS0` and `PPS3`, which no table defines for `RP05`.
4. **Kernel log:** the SSD and its port stay in D3hot.

```
nvme 0000:04:00.0: platform quirk: setting simple suspend
nvme 0000:04:00.0: PCI PM: Sleep power state: D3hot
pcieport 0000:00:1c.4: PCI PM: Sleep power state: D3hot
```

The name `LnlM_Rvp` refers to an Intel reference board. The port assignment of that board possibly remained in this firmware.

The [Intel datasheet](https://cdrdv2-public.intel.com/829568/829568-004.pdf) (829568, revision 004) supports this request. For Modern Standby, the platform
devices must be "at RTD3 (or disabled)" (section 11.4.5). Both PCIe controllers support RTD3 (section 20.1, table 65).

## Steps to see the problem

1. Run `journalctl -k -b -g "simple suspend"`. The message from the kernel log appears.
2. Run `ls /sys/bus/pci/devices/0000:00:1c.4/firmware_node/`. There is no `power_resources_D3hot`. The Thunderbolt port `0000:00:07.0` has one.
3. Disconnect the charger. Let the computer sleep for 30 minutes. Compare `/sys/class/power_supply/BAT0/energy_now` before and after.
4. Start with the kernel parameter `nvme.noacpi=1`. Do step 3 again.

## Not tested

- Windows, the original Lenovo SSD, and other SSD models.
- The voltage at the SSD connector. The conclusion that the SSD keeps its power comes from the ACPI tables, the kernel log and the battery measurements.

Another [T14s Gen 6 owner](https://discussion.fedoraproject.org/t/thinkpad-t14s-g6-intel-high-battery-drain-during-suspend-1-3-h-f42/165042)
reports the same battery use. The cause on that computer is not confirmed.

All data and tools: <https://github.com/Reutertu3/LunarLake_DeepDive>
