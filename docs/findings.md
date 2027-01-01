# Findings

All tests: one Core Ultra 7 258V, battery power, constant brightness, 20 s for each idle run, two runs for each
setting. No keyboard or touchpad activity occurred.

## Idle

| EPP | EPB | SoC power | PC10 |
|---|---|---|---|
| 255 `power` | 6 | 0.60 / 0.89 / 0.28 / 0.49 / 1.04 / 0.67 W | 35 / 0 / 79 / 57 / 2 / 39 % |
| 255 `power` | **8** | **0.13 / 0.16 W** | **94 / 94 %** |
| 255 `power` | 15 | 0.14 / 0.16 W | 94 / 93 % |
| 192 `balance_power` | 6 | 0.78 / 0.60 W | 27 / 47 % |
| 192 `balance_power` | **8** | **0.17 / 0.12 / 0.17 / 0.19 W** | **92 / 94 / 92 / 91 %** |

- EPB causes the improvement. EPP alone does not.
- At EPB 6, the LP-E core cluster prevented deep idle for up to 1000 ms in each second. At EPB 8: about 50 ms.
- EPB 15 is not better than EPB 8.

Battery power, 5-minute runs, display on, no input:

| EPB | SoC power | PC10 | Battery power |
|---|---|---|---|
| 6 | 0.58 / 0.79 W | 40 / 18 % | 2.24 / 2.36 W |
| **8** | **0.20 / 0.22 W** | 84 / 84 % | **2.10 / 2.13 W** |

EPB 8 decreases the battery power at idle by 0.19 W (8 %).

These changes gave no improvement at EPB 6: HFI interrupt off, HWP interrupts off.
At EPB 6, the `teo` idle governor gave 0.60 / 0.63 W, which is much less effective than EPB 8.

## Light load

`tools/light.py`: three tasks, each does the same work 60 times in a second. Each run: 6 s. EPP 255, EPB 8 and `menu`,
unless the table gives a different value. **The display was off in all runs of this table.**

| Setting | SoC power, all runs | Mean |
|---|---|---|
| Base | 0.71 / 0.75 / 0.74 / 0.79 / 0.66 / 0.61 / 0.75 / 0.83 / 0.92 / 0.70 / 0.73 / 0.71 / 0.82 / 0.64 W | 0.74 W |
| **EPB 6** | 1.33 / 1.18 / 1.43 / 1.31 W | 1.31 W |
| Governor `teo` | 1.10 / 1.23 W | 1.17 W |
| Governor `nap` | 0.93 / 1.00 W | 0.97 W |
| Tasks only on P-cores | 0.84 / 0.91 W | 0.88 W |
| **Tasks only on LP-E cores** | 0.64 / 0.66 / 0.68 / 0.63 / 0.65 / 0.59 / 0.62 / 0.68 W | 0.64 W |
| Timer slack 1 ms | 0.62 / 0.62 / 0.62 / 0.79 / 0.64 / 0.79 W | 0.68 W |
| Timer slack 4 ms | 0.67 / 0.79 W | 0.73 W |
| Timer slack 8 ms | 0.67 / 0.73 W | 0.70 W |
| Tasks only on CPU 4 | 0.65 / 0.70 W | 0.68 W |
| EPB 15 | 0.77 / 0.84 W | 0.81 W |
| EPP 192 | 0.71 / 0.70 W | 0.71 W |
| EPP 128 | 0.84 / 0.76 W | 0.80 W |
| Maximum clock 50 % | 0.71 / 0.85 W | 0.78 W |
| Maximum clock 30 % | 0.88 / 0.72 W | 0.80 W |
| Fabric limit 10 | 0.90 / 0.82 W | 0.86 W |
| HFI interrupt off | 0.71 / 0.70 W | 0.71 W |
| HWP interrupts off | 0.93 / 0.83 W | 0.88 W |
| ASPM `powersupersave` | 0.74 / 0.68 W | 0.71 W |

The most important settings again, with the display on:

| Setting | SoC power | Mean |
|---|---|---|
| Base | 0.81 / 0.69 W | 0.75 W |
| EPB 6 | 1.13 / 1.22 W | 1.18 W |
| Tasks only on LP-E cores | 0.56 / 0.51 W | 0.54 W |

- EPB 8 decreases the power by 44 % (display off) and 36 % (display on).
- `menu` is the best available governor. A custom governor is not necessary: PC10 is already 94 % at idle.
- LP-E cores decrease the power by 13 % (display off) and 29 % (display on). This does not help at idle:
  with `AllowedCPUs=4-7` for `system.slice`, the SoC power was 0.28 / 0.29 W. Base: 0.28 / 0.27 W.
- The base runs differ by up to 0.3 W. Thus a small difference between two-run settings is not proof.

### Idle governors at idle (EPB 8, display off, 10 s for each run)

| Governor | SoC power | PC10 |
|---|---|---|
| **`menu`** | **0.39 / 0.44 W** | 74 / 73 % |
| `nap` | 0.67 / 0.63 W | 52 / 55 % |
| `teo` | 1.10 / 1.08 W | 25 / 25 % |

More background timers operated in this test than in the first idle tests (430 against 93 interrupts in each second).
Thus compare these values only with each other. The same applies to the next test.

HFI interrupt off: 0.39 / 0.32 W. HWP interrupts off: 0.36 / 0.32 W. Base: 0.39 / 0.40 W. The difference is not proof.
Battery power with the display off was 0.9 to 1.2 W. With the display on, it was 2.3 to 2.6 W.

One earlier test of `teo` and `nap` was rejected. The display went off during the test: the two base runs gave
2.07 W and 0.38 W, and the battery power decreased from 4.1 W to 1.0 W.

## Platform sleep states

S0i2.1 and S0i2.2 need the USB controller off. In the first EPB 8 runs, S0i2.2 was active for 62 % of the time.
After `tlp start`, S0i2.1 and S0i2.2 were 0 % and S0i2.0 was 85 to 88 %.
TLP sets `power/control` to `on` for each USB device with an input interface. The built-in camera has one.
`USB_ALLOWLIST` prevents this. After the correction, S0i2.2 operated again.

| Built-in USB devices (idle, display on, 20 s) | SoC power | S0i2.2 | Battery power |
|---|---|---|---|
| **Can sleep** | **0.28 / 0.27 W** | 25 / 23 % | 2.37 / 2.43 W |
| Always awake | 0.32 / 0.34 W | 0 / 0 % | 2.62 / 2.78 W |

The battery power decreased by about 0.3 W. The battery sensor is slow, thus this value is not accurate.
The test kept all three built-in USB devices awake. TLP kept only the camera awake, thus its effect can be smaller.

## Full load, 8 cores, 5 s bursts

| Setting | Speed | SoC power | Work per joule |
|---|---|---|---|
| EPP 255 | 1077 MB/s | 8.7 W | 124 MB/J |
| EPP 192 | 1715 MB/s | 17.6 W | 98 MB/J |
| EPP 192, PL2 15 W | 1564 MB/s | 15.0 W | 104 MB/J |
| EPP 192, PL2 10 W | 1162 MB/s | 10.0 W | 116 MB/J |

### Fabric ratio limit (EPP 255, three runs each)

| Limit | Speed | SoC power | Work per joule |
|---|---|---|---|
| 46 (default) | 1084 / 1060 / 1067 MB/s | 8.8 / 8.7 / 8.7 W | 123 / 122 / 122 MB/J |
| 10 | 1194 / 1188 / 1204 MB/s | 10.1 / 10.0 / 10.1 W | 118 / 118 / 119 MB/J |

A limit of 10 increases speed by 12 % and power by 16 %. Work per joule decreases by 3 %. Do not use it to save energy.
Limits of 20 and 30 have no effect: the fabric operated at a ratio of 11–15.
One earlier test is not included. Its last default run was 13.7 W, with an unknown cause.

## Registers

| MSR | Function | Result |
|---|---|---|
| 0x1B0 | EPB | Use 8 |
| 0x610 | PL1, PL2 | Not locked. A lower limit increases work per joule |
| 0x620 | Fabric ratio, 4–46 | No energy saving |
| 0x1A2 | Temperature target | Not tested. Can decrease heat and speed |
| 0xE2 | Package C-state limit | Locked at C10, which is correct |
| 0x1B2, 0x773 | HFI and HWP interrupts | No improvement |
| 0x150, 0x194, 0x195 | Voltage | Locked. Refer to [Undervolting](undervolt.md) |

A scan found 752 readable registers and no new switch. Refer to the [complete list](registers.md). Seven telemetry regions have no public definition. One region
(GUID 0x11646436) repeats the PC10 counter 16 times. The other regions gave no useful data.

## Settings that are not tested yet

A read-only scan (MSR 0x0 to 0x19ff, without 0x4e, 0x4f and 0x800 to 0x8ff) and a check of the kernel settings gave these candidates:

| Setting | Now | Possible effect |
|---|---|---|
| MSR 0xE2, bits 26 and 28: C1 demotion | On | The CPU can select C1 when Linux requests a deeper state. Linux has a switch, but not for Lunar Lake |
| `intel_pstate/hwp_dynamic_boost` | On | Higher clock after disk access |
| `iwlmld power_scheme` | 2 | 3 decreases Wi-Fi power and increases the delay |

Linux marks Lunar Lake with a `MONITOR` hardware bug. Thus it wakes a core with an interrupt. Do not disable this correction.

### First results: demotion and race to halt

| Setting | Idle, SoC power | Light load, SoC power |
|---|---|---|
| Base | 0.31 W (one run rejected) | 0.76 / 0.70 W |
| C1 demotion off | 0.29 / 0.30 W | 0.65 / 0.74 W |
| Package demotion off | 0.29 / 0.25 W | 0.55 / 0.73 W |
| Second test: base | 0.26 / 0.29 / 0.26 / 0.27 W | |
| Second test: package demotion off | 0.30 / 0.30 / 0.27 / 0.30 W | |
| Race to halt off | 0.31 / 0.37 W | 1.05 / 0.92 W, and slower |

Keep race to halt on. Demotion off gives no improvement.

## Lazy RCU

Boot options: `rcu_nocbs=all rcutree.enable_rcu_lazy=1`. Display on. Order of the starts: lazy, normal, normal, lazy.

| Test | Normal | Lazy RCU |
|---|---|---|
| Idle, SoC power | 0.16 / 0.16 / 0.14 / 0.22 / 0.12 / 0.16 W | 0.16 / 0.23 / 0.14 / 0.17 / 0.17 / 0.16 W |
| Idle, S0i2.2 | 64 to 70 % | 62 to 67 % |
| Constant light load, first start | 0.58 / 0.59 / 0.50 / 0.54 W (mean 0.55) | 0.52 / 0.43 / 0.35 / 0.49 W (mean 0.45) |
| Constant light load, second start | 0.47 / 0.56 / 0.46 / 0.46 / 0.40 / 0.42 W (mean 0.46) | 0.94 / 0.64 / 0.45 / 0.48 / 0.56 / 1.11 W (mean 0.70) |

- At idle, there is no difference.
- At light load, the two starts give opposite results. The median of all runs is 0.51 W with lazy RCU and 0.49 W
  without it. Thus there is no proven gain. Do not use these options.
- The cause of the 0.94 W and 1.11 W runs is not known.

## Use with an active screen

When the screen changes continuously, the SoC power is about 2 W and PC10 is 0 %. Test: `tools/light.py`, 5 s runs.

| Setting | SoC power |
|---|---|
| Base (EPB 8) | 2.13 / 2.06 W |
| EPB 6 | 2.29 / 2.32 W |
| Governor `teo` | 2.19 / 2.12 W |
| Maximum clock 50 %, 30 % | 2.20 / 2.04 W, 2.15 / 2.06 W |
| Fabric limit 10 | 2.09 / 2.07 W |
| `hwp_dynamic_boost` off | 2.07 / 2.08 W |
| Race to halt off | 2.07 / 2.06 W, and slower |
| HFI interrupt off | 2.09 / 2.06 W |
| Demotion off (C1, package), 6 s runs | 2.07 W, 2.10 W (mean). Base: 2.08 W |

- Only EPB has a clear effect.
- The cores use only 0.6 W. The other 1.3 W is the remaining part of the SoC, which cannot sleep.
- The P-core cluster prevents PC6 for 999 ms in each second. The total work is only about one third of one core.
- With all programs of one user on the LP-E cores: 1.84 / 1.82 / 1.84 / 1.81 W. Without: 1.95 / 1.90 / 1.91 / 1.93 W (-5 %).
  The P-core cluster stayed awake. The graphics interrupt, the RCU thread and the kernel work queues stayed on it.

### All light work on the LP-E cores (`lpe on`)

This setting moves programs, system services, the graphics interrupt, the kernel work queues and the RCU thread to
CPUs 4 to 7. Then the P-core cluster can sleep.

| Test | Base | `lpe on` | Change |
|---|---|---|---|
| Active screen, 6 s runs, no input | 1.87 / 1.90 / 1.96 / 1.93 W | 1.59 / 1.53 / 1.55 / 1.54 W | -19 % |
| P-core cluster prevents PC6 | 998 to 999 ms/s | 217 to 347 ms/s | |
| Constant light load | 0.71 / 0.68 W | 0.50 / 0.49 W | -29 % |
| Full load, all available cores | 1039 / 1063 MB/s | 569 / 558 MB/s | -46 % |

At EPP 255, one LP-E core (182 / 184 MB/s) is faster than one P-core (159 / 161 MB/s) and uses less power.
Thus only work that uses many cores becomes slower. The battery sensor was too slow to show a saving in these runs.
Another 8 runs are not included, because the computer was used.

## Sleep (s2idle)

One sleep of 2971 s had 2969 s of hardware sleep (99.9 %). At least 70 % of that time was in S0i2.2.

`tools/sleep.py 1800`, charger disconnected, all runs. The battery sensor has steps of 10 mWh (0.02 W):

| Run | Change | S0i2.2 | Battery |
|---|---|---|---|
| 1 | none | 100 % | 370 mWh, 0.74 W, 1.29 % per hour |
| 2 | Wi-Fi off | 100 % | 360 mWh, 0.72 W, 1.26 % per hour |
| 3 | Wi-Fi off | 100 % | 360 mWh, 0.72 W, 1.26 % per hour |
| 4 | none | 100 % | 350 mWh, 0.70 W, 1.22 % per hour |
| 5 | `nvme.noacpi=1` | 100 % | 120 mWh, **0.24 W**, 0.42 % per hour |
| 6 | `nvme.noacpi=1` | 100 % | 140 mWh, **0.28 W**, 0.49 % per hour |
| 7 | none | 100 % | 370 mWh, 0.74 W, 1.29 % per hour |

Hardware sleep was 99.9 % in all runs. Bluetooth was off in runs 1 to 4. Wi-Fi makes no difference.
The BIOS option *Always On USB* was off in all runs. The keyboard light goes off during sleep.
Thus these two are not the cause of the remaining 0.26 W.

**The SSD setting decreases the sleep power by about 64 %.** Runs 1 to 4 also had the kernel parameters for lazy RCU.
Run 7 did not. Thus runs 5, 6 and 7 differ only in `nvme.noacpi=1`, and lazy RCU has no effect during sleep.

### Cause: the SSD is shut down, but probably keeps its power

The SoC was in its deepest state in all runs. Thus the difference is outside the SoC.
The firmware requests "simple suspend" for the SSD. Thus Linux shuts the SSD down for each sleep
and does not use its low-power state. This saves the most power if the computer then removes the power of the SSD.

- The kernel log of a sleep shows the SSD and its port (`RP05`) in D3hot, not in D3cold. The Thunderbolt parts are in D3cold.
- The ACPI tables contain a power switch for the ports `RP02` and `RP04`, but not for `RP05`. The name of that table is `LnlM_Rvp`,
  which is an Intel reference board. `_PS3` of `RP05` calls a method that does not exist for this port.
  Thus Linux has no ACPI method to remove the power of the SSD.
- With `nvme.noacpi=1`, Linux puts the SSD into its lowest power state (2.5 mW in the data of this SSD, a Lexar NM790).
  The SSD does not restart after the sleep. The log shows no SSD errors in three sleeps.

To see the states: `echo "file drivers/pci/pci-driver.c +p" > /proc/dynamic_debug/control` as root, then sleep one time.
On [some computers](https://community.frame.work/t/high-power-drain-when-suspended-due-to-acpi-table-with-workaround/85433)
`nvme.noacpi=1` increases the drain. [Some SSDs](https://github.com/fosskar/nixfiles/pull/1861) possibly do not wake. Other SSDs are not tested here.

### Reports and other data

- A [ThinkPad T14s Gen 6 owner](https://discussion.fedoraproject.org/t/thinkpad-t14s-g6-intel-high-battery-drain-during-suspend-1-3-h-f42/165042)
  reports the same value: 1.3 % per hour.
- An [Ubuntu report](https://www.mail-archive.com/ubuntu-bugs@lists.ubuntu.com/msg6207020.html) for the same model gives 1.3 % with Ubuntu 25.04
  and 0.3 % with a 24.04.3 live image. It names the `xe` driver: its runtime status stays "unsupported".
  Here, the status is supported and the graphics unit suspends when the display is off. Thus that sign is absent.
- `last_hw_sleep` in `/sys/power/suspend_stats` overflows after 71 minutes. A sleep of 5650 s showed 1352 s. The correct
  value is 5647 s (99.9 %). The tools use the PMC counters.

The system log of 8 weeks shows about 8100 very short sleeps in five groups. The computer woke immediately, and the
desktop started a new sleep after about 11 s. This continued for up to 26 hours and used the battery.

| Date | Cycles | Cause |
|---|---|---|
| 9 November | 73 or more | Not known. The log starts during the loop |
| 30 November, kernel 6.18 LTS | 550 | `btintel_pcie` returned -16. This is a [known Bluetooth driver error](https://github.com/bluez/bluetooth-next/pull/834) |
| 2 December | 5 | Not known |
| 12 and 13 December, kernel 7.3.7 | 7452 | Not known. The lid was closed. The sleep started correctly, and then an unknown event stopped it |

`install.sh --lab` installs a log for the cause of each wake: `journalctl -t lnl-wake`.

## Hibernation after sleep

Sleep uses about 0.26 W. Hibernation turns the computer off, and has a fixed cost for each cycle. All runs, charger disconnected:

| Run | Time | Battery | Contains |
|---|---|---|---|
| Hibernation | 99 s | 150 mWh | Write the image, start, read the image |
| Sleep, then hibernation: sleep part | 121 s | 30 mWh | Sleep only |
| Sleep, then hibernation: hibernation part | 84437 s (23.5 h) | 180 mWh | Write the image, 23.5 h off, start, read the image |

- At 0.26 W, sleep for 23.5 h would use about 6100 mWh (calculated).
- One cycle costs 150 to 180 mWh. Thus hibernation uses less than sleep after 35 to 42 minutes (calculated).
- The image had 7.3 GiB. The restoration was slower than a normal start. The time was not measured.
- EPB stays at 8 after hibernation.

These items are necessary:

1. A swap file or swap partition, and the kernel parameters `resume=` and `resume_offset=`. For a swap file on ext4, the offset is
   the first `physical_offset` from `filefrag -v`.
2. A time limit for systemd. Without `HibernateDelaySec`, the computer hibernates only when the battery is almost empty:

   ```ini
   # /etc/systemd/sleep.conf.d/hibernate.conf
   [Sleep]
   HibernateDelaySec=2h
   HibernateOnACPower=no
   ```

3. The sleep mode "sleep, then hibernate" in the desktop settings. KDE uses normal sleep without a message if hibernation is not available.
4. No program with secret memory (`memfd_secret`). The kernel blocks hibernation while such memory exists.
   `/sys/power/disk` then shows `[disabled]`. To find the program, search for `secretmem` in `/proc/*/maps` as root.

**Caution:** hibernation writes the memory to the disk. If the disk has no encryption, a person with the disk can read this data.
systemd also writes the EFI variable `HibernateLocation` and removes it after the start.

### Bluetooth during sleep

Linux sets the Bluetooth controller to D3hot for sleep. It is not necessary to block Bluetooth first.
One run with Bluetooth on: 243 s, 100 % in S0i2.2, 20 mWh. This run is too short for a power value. A long run is not tested.

## Measurement rules

- Do not run a monitor program during a test. Frequent reads can prevent deep idle.
- Keep the brightness constant. Make sure that the display does not go off during a test.
- The battery sensor is slow. Use runs of 5 minutes or more to compare battery power.
- Do each test two times, in mirrored order. Idle results at EPB 6 are not stable.

## Sources

- [intel-lpmd tuning for Lunar Lake](https://github.com/omacom/omarchy-pkgs/pull/4470): first report of EPP 192 with EPB 8
- [Intel PMT definitions](https://github.com/intel/Intel-PMT/tree/main/xml/LNL)
- [intel_idle.c](https://github.com/torvalds/linux/blob/master/drivers/idle/intel_idle.c): no Lunar Lake table. `intel_idle.table` can change the ACPI values. Not tested
