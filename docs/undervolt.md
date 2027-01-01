# Undervolting

> [!IMPORTANT]
> **Undervolting is not possible from Linux on the test computer** (ThinkPad T14s Gen 6, BIOS 1.17).

| Check | Value | Meaning |
|---|---|---|
| MSR 0x194, bit 20 | 1 | Overclocking lock is on until reset |
| MSR 0x195, bit 1 | 1 | Undervolt protection is on. Software cannot stop it |
| MSR 0x150, write −10 mV | Reads back 0 mV | The CPU ignores the write |

**Alternative:** decrease PL2, or use EPP `power`. The cores then use a lower voltage and clock. Refer to [Findings](findings.md#full-load).

## Check your computer

Save your work, then run `sudo lnl-lab uv-test`. It writes −10 mV, reads the value and writes 0 mV.
The kernel sets a taint flag until the next restart.

## Other methods

| Method | Result |
|---|---|
| Kernel module | No. It uses the same registers and the same lock |
| EFI program | Very unlikely. The firmware sets the lock first |
| Resume from S3 sleep, which can lose locks | Not available. This computer has only `s2idle` |
| Lenovo firmware options (`think-lmi`) | No voltage, overclocking or protection option |
| Hidden firmware variable `CpuSetup` | **Dangerous.** It has the overclocking lock (offset 0xFA), but no option for undervolt protection |
| Modified BIOS | Not in the scope of this repository |

> [!WARNING]
> Do not write to `CpuSetup`. An incorrect value can prevent startup. The offsets are different for each BIOS version.

<details>
<summary>Full search</summary>

- **MSR scan** (0x0 to 0x19ff, CPU 0 and 4, read-only, without 0x4e, 0x4f and 0x800 to 0x8ff): no other voltage control with a public definition.
- **Voltage mailbox** (0x150): all five planes answer 0 to the capability question. There is no voltage control.
- **Memory-mapped registers and PCI configuration:** not tested.
- **AC Loadline**, a hidden BIOS option: can possibly decrease the voltage at load. Not tested.
- **Other users:** no working undervolt found for Core Ultra 200V.
- **MSR 0x603:** possibly voltage regulator settings, without a public definition. Its value (0x0036000000363636) did not change in 236 reads
  at idle, light load and full load, while the core voltage changed between 0.61 V and 0.76 V. Thus it is a setting, not a measurement. Do not write to it.

</details>
