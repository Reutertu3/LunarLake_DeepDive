# Undervolting

**Result: undervolting is not possible from Linux on the test computer** (ThinkPad T14s Gen 6, BIOS 1.17).

| Check | Value | Meaning |
|---|---|---|
| MSR 0x194, bit 20 | 1 | Overclocking lock is on until reset |
| MSR 0x195, bit 1 | 1 | Undervolt protection is on |
| MSR 0x150, write -10 mV | Reads back 0 mV | The CPU ignores the write |

Do this check on your computer: `sudo lnl-lab uv-test`. The tool writes -10 mV, reads the value and writes 0 mV.
Save your work first. The kernel sets a taint flag until the next restart.

## Full search for another method

| Search | Result |
|---|---|
| Read-only scan of MSRs 0x0 to 0x19ff, CPU 0 and CPU 4. Not included: 0x4e, 0x4f, 0x800 to 0x8ff | No other voltage control with a public definition |
| Memory-mapped registers (MCHBAR, PMC, graphics) and PCI configuration | Not tested |
| Voltage mailbox (0x150), capability question | All five planes answer 0: no voltage control |
| MSR 0x195 | Read-only. Software cannot stop undervolt protection |
| Official Lenovo firmware options (`think-lmi`) | No voltage, overclocking or protection option |
| Resume from S3 sleep, which can lose locks | Not available. This computer has only `s2idle` |
| Reports of other users | No working undervolt found for Core Ultra 200V |

MSR 0x603 possibly contains voltage regulator settings. Intel gives no public definition for Lunar Lake.
Its value is 0x0036000000363636. It did not change in 236 reads at idle, light load and full load (EPP 255).
In the same test, the core voltage changed between 0.61 V and 0.76 V. Thus the register is a setting, not a measurement.
Do not write to it.

## Other methods

| Method | Result |
|---|---|
| Kernel module | No. It uses the same registers and the same lock |
| EFI program | Very unlikely. The firmware sets the lock first |
| Hidden firmware variable | Not recommended. See below |
| Modified BIOS | Not in the scope of this repository |

The BIOS has hidden options in the variable `CpuSetup`. One option is the overclocking lock (offset 0xFA).
There is no option for undervolt protection. Thus a change to the first lock is probably not sufficient.
A hidden AC Loadline option can possibly decrease the voltage at load. This is not tested.

**WARNING: Do not write to `CpuSetup`. An incorrect value can prevent startup. The offsets are different for each
BIOS version.**

## Alternative

Decrease PL2, or use EPP `power`. The cores then operate at a lower voltage and frequency.
Refer to [Findings](findings.md).
