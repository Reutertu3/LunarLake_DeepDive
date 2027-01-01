# Findings

One computer ([test setup](../README.md#test-setup)), charger disconnected, constant brightness, no input during the runs.
Open a **Data** line to see all runs.

## Summary

| Setting | Result | Use it? |
|---|---|---|
| [EPB 8](#epb-8) | SoC power: −77 % at idle, −36 to −44 % at light load | **Yes** |
| [`nvme.noacpi=1`](#sleep-s2idle) | Sleep: −64 % | **Yes**, after a test |
| [Hibernation after sleep](#hibernation-after-sleep) | 180 mWh in 23.5 hours | **Yes** |
| [Sleep of built-in USB devices](#usb-devices) | About −0.3 W at idle | **Yes** |
| [LP-E cores only](#lp-e-cores-only) | SoC power: −19 % with an active screen. Speed: −46 % with all cores busy | For light work |
| [EPP 255, lower PL2](#full-load) | More work per joule, less speed | On battery |
| [Idle governor `menu`](#idle-governors) | Better than `teo` and `nap` | Keep it |
| [Undervolting](undervolt.md) | Locked | Not possible |

**No proven gain:** EPB 15, timer slack, [lazy RCU](#lazy-rcu), [C1 and package demotion off, race to halt off](#c-state-demotion-and-race-to-halt), `hwp_dynamic_boost` off,
HFI and HWP interrupts off, [fabric limit](#full-load), clock limits, ASPM `powersupersave`.

**Not tested:** `iwlmld power_scheme=3`, `intel_idle.table`, temperature target (MSR 0x1A2).

## EPB 8

![SoC power with EPB 6 and EPB 8](soc.svg)

- At EPB 6, the LP-E cluster prevents deep idle for up to 1000 ms in each second. At EPB 8: about 50 ms.
- PC10 increases to 91–94 %. Battery power at idle decreases by 0.19 W (8 %), because the screen and other parts use most of it.
- In the same runs, the SoC sensor shows a decrease of 0.48 W. The cause of this difference is not known.
- EPP alone does not give this improvement.

<details>
<summary>Data: idle, 20 s runs</summary>

| EPP | EPB | SoC power | PC10 |
|---|---|---|---|
| 255 `power` | 6 | 0.60 / 0.89 / 0.28 / 0.49 / 1.04 / 0.67 W | 35 / 0 / 79 / 57 / 2 / 39 % |
| 255 `power` | **8** | **0.13 / 0.16 W** | **94 / 94 %** |
| 255 `power` | 15 | 0.14 / 0.16 W | 94 / 93 % |
| 192 `balance_power` | 6 | 0.78 / 0.60 W | 27 / 47 % |
| 192 `balance_power` | **8** | **0.17 / 0.12 / 0.17 / 0.19 W** | **92 / 94 / 92 / 91 %** |

</details>

<details>
<summary>Data: idle, 5-minute runs, battery power</summary>

| EPB | SoC power | PC10 | Battery power |
|---|---|---|---|
| 6 | 0.58 / 0.79 W | 40 / 18 % | 2.24 / 2.36 W |
| **8** | **0.20 / 0.22 W** | 84 / 84 % | **2.10 / 2.13 W** |

At EPB 6, the `teo` governor gave 0.60 / 0.63 W. HFI and HWP interrupts off gave no improvement.

</details>

<details>
<summary>Data: light load, all settings</summary>

`tools/light.py`: three tasks, 60 times in a second. 6 s runs, EPP 255, EPB 8, `menu`. Display off:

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

Display on:

| Setting | SoC power | Mean |
|---|---|---|
| Base | 0.81 / 0.69 W | 0.75 W |
| EPB 6 | 1.13 / 1.22 W | 1.18 W |
| Tasks only on LP-E cores | 0.56 / 0.51 W | 0.54 W |

The base runs differ by up to 0.3 W. Thus a small difference between two runs is not proof.

</details>

<details>
<summary>Data: active screen</summary>

When the screen changes continuously, the SoC uses about 2 W and PC10 is 0 %. The cores use only 0.6 W of this. 5 s runs:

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

</details>

## Idle governors

`menu` is the best governor at idle and at light load. A custom governor is not necessary, because PC10 is already 94 %.

<details>
<summary>Data: EPB 8, display off, 10 s runs</summary>

| Governor | SoC power | PC10 |
|---|---|---|
| **`menu`** | **0.39 / 0.44 W** | 74 / 73 % |
| `nap` | 0.67 / 0.63 W | 52 / 55 % |
| `teo` | 1.10 / 1.08 W | 25 / 25 % |

- More timers operated than in the first idle tests (430 against 93 interrupts in each second). Compare these values only with each other.
- HFI interrupt off: 0.39 / 0.32 W. HWP interrupts off: 0.36 / 0.32 W. Base: 0.39 / 0.40 W.
- Battery power: 0.9 to 1.2 W with the display off, 2.3 to 2.6 W with the display on.
- One earlier test was rejected, because the display went off. Its base runs gave 2.07 W and 0.38 W, and the battery power decreased from 4.1 W to 1.0 W.

</details>

## USB devices

One awake USB device prevents S0i2.1 and S0i2.2, the two deepest platform states. TLP keeps each device awake that has an input
interface. The built-in camera has one. `USB_ALLOWLIST` corrects this.

<details>
<summary>Data: idle, display on, 20 s runs</summary>

| Built-in USB devices (idle, display on, 20 s) | SoC power | S0i2.2 | Battery power |
|---|---|---|---|
| **Can sleep** | **0.28 / 0.27 W** | 25 / 23 % | 2.37 / 2.43 W |
| Always awake | 0.32 / 0.34 W | 0 / 0 % | 2.62 / 2.78 W |

The test kept three built-in devices awake. TLP kept only the camera awake, thus its effect can be smaller. With TLP, S0i2.2 decreased from 62 % to 0 %, and S0i2.0 was 85 to 88 %. The battery sensor is slow, thus the 0.3 W is not accurate.

</details>

## LP-E cores only

`lpe on` moves programs, services, the graphics interrupt, the kernel work queues and the RCU thread to CPUs 4 to 7.
The P-cores can then sleep. At idle, this gives no gain. A saving in battery power is not proven.

<details>
<summary>Data</summary>

| Test | Base | `lpe on` | Change |
|---|---|---|---|
| Active screen, 6 s runs, no input | 1.87 / 1.90 / 1.96 / 1.93 W | 1.59 / 1.53 / 1.55 / 1.54 W | -19 % |
| P-core cluster prevents PC6 | 998 to 999 ms/s | 217 to 347 ms/s | |
| Constant light load | 0.71 / 0.68 W | 0.50 / 0.49 W | -29 % |
| Full load, all available cores | 1039 / 1063 MB/s | 569 / 558 MB/s | -46 % |

- One LP-E core (182 / 184 MB/s) is faster than one P-core (159 / 161 MB/s) at EPP 255. Thus only work on many cores becomes slower.
- Another 8 runs are not included, because the computer was used.
- Only the programs of one user on the LP-E cores: 1.84 / 1.82 / 1.84 / 1.81 W. Without: 1.95 / 1.90 / 1.91 / 1.93 W (−5 %).
- Only `system.slice` on the LP-E cores, idle: 0.28 / 0.29 W. Base: 0.28 / 0.27 W.

</details>

## Full load

A lower power limit gives more work per joule. A lower fabric limit does not.

<details>
<summary>Data: 8 cores, 5 s bursts</summary>

| Setting | Speed | SoC power | Work per joule |
|---|---|---|---|
| EPP 255 | 1077 MB/s | 8.7 W | 124 MB/J |
| EPP 192 | 1715 MB/s | 17.6 W | 98 MB/J |
| EPP 192, PL2 15 W | 1564 MB/s | 15.0 W | 104 MB/J |
| EPP 192, PL2 10 W | 1162 MB/s | 10.0 W | 116 MB/J |

Fabric ratio limit, EPP 255:

| Limit | Speed | SoC power | Work per joule |
|---|---|---|---|
| 46 (default) | 1084 / 1060 / 1067 MB/s | 8.8 / 8.7 / 8.7 W | 123 / 122 / 122 MB/J |
| 10 | 1194 / 1188 / 1204 MB/s | 10.1 / 10.0 / 10.1 W | 118 / 118 / 119 MB/J |

Limits of 20 and 30 have no effect, because the fabric operated at a ratio of 11–15. One earlier test is not included: its last default run was 13.7 W, with an unknown cause.

</details>

## Lazy RCU

No difference at idle. At light load, two starts gave opposite results. Do not use it.

<details>
<summary>Data: <code>rcu_nocbs=all rcutree.enable_rcu_lazy=1</code></summary>

| Test | Normal | Lazy RCU |
|---|---|---|
| Idle, SoC power | 0.16 / 0.16 / 0.14 / 0.22 / 0.12 / 0.16 W | 0.16 / 0.23 / 0.14 / 0.17 / 0.17 / 0.16 W |
| Idle, S0i2.2 | 64 to 70 % | 62 to 67 % |
| Constant light load, first start | 0.58 / 0.59 / 0.50 / 0.54 W (mean 0.55) | 0.52 / 0.43 / 0.35 / 0.49 W (mean 0.45) |
| Constant light load, second start | 0.47 / 0.56 / 0.46 / 0.46 / 0.40 / 0.42 W (mean 0.46) | 0.94 / 0.64 / 0.45 / 0.48 / 0.56 / 1.11 W (mean 0.70) |

Order of the starts: lazy, normal, normal, lazy. Median at light load: 0.51 W with lazy RCU, 0.49 W without. The cause of the 0.94 W and 1.11 W runs is not known.

</details>

## C-state demotion and race to halt

Keep race to halt on. C-state demotion off gives no improvement.

<details>
<summary>Data</summary>

| Setting | Idle, SoC power | Light load, SoC power |
|---|---|---|
| Base | 0.31 W (one run rejected) | 0.76 / 0.70 W |
| C1 demotion off | 0.29 / 0.30 W | 0.65 / 0.74 W |
| Package demotion off | 0.29 / 0.25 W | 0.55 / 0.73 W |
| Second test: base | 0.26 / 0.29 / 0.26 / 0.27 W | |
| Second test: package demotion off | 0.30 / 0.30 / 0.27 / 0.30 W | |
| Race to halt off | 0.31 / 0.37 W | 1.05 / 0.92 W, and slower |

</details>

## Sleep (s2idle)

![Battery power during sleep and at idle](battery.svg)

- The SoC sleeps correctly: 99.9 % hardware sleep, 100 % in S0i2.2. The remaining power is outside the SoC.
- **Most of it was the SSD.** `nvme.noacpi=1` decreases 0.72 W to 0.26 W.
- Wi-Fi, *Always On USB*, the keyboard light and lazy RCU are not the cause of the remaining power.

<details>
<summary>Data: 30-minute runs</summary>

| Run | Change | S0i2.2 | Battery |
|---|---|---|---|
| 1 | none | 100 % | 370 mWh, 0.74 W, 1.29 % per hour |
| 2 | Wi-Fi off | 100 % | 360 mWh, 0.72 W, 1.26 % per hour |
| 3 | Wi-Fi off | 100 % | 360 mWh, 0.72 W, 1.26 % per hour |
| 4 | none | 100 % | 350 mWh, 0.70 W, 1.22 % per hour |
| 5 | `nvme.noacpi=1` | 100 % | 120 mWh, **0.24 W**, 0.42 % per hour |
| 6 | `nvme.noacpi=1` | 100 % | 140 mWh, **0.28 W**, 0.49 % per hour |
| 7 | none | 100 % | 370 mWh, 0.74 W, 1.29 % per hour |

The battery sensor has steps of 10 mWh (0.02 W). Bluetooth was off in runs 1 to 4. Runs 1 to 4 also had lazy RCU. Runs 5, 6 and 7 differ only in `nvme.noacpi=1`. One earlier sleep of 2971 s had 2969 s of hardware sleep.

</details>

### Cause: no power switch for the SSD

1. The firmware requests "simple suspend". Thus Linux shuts the SSD down for each sleep.
2. The ACPI tables have a power switch for the ports `RP02` and `RP04`, but not for the SSD port `RP05`.
3. The SSD stays in D3hot and probably keeps its power. With `nvme.noacpi=1`, it uses its own low-power state (2.5 mW).

The [report to Lenovo](lenovo-report.md) has the details. On [some computers](https://community.frame.work/t/high-power-drain-when-suspended-due-to-acpi-table-with-workaround/85433)
the parameter increases the drain, and [some SSDs](https://github.com/fosskar/nixfiles/pull/1861) possibly do not wake.

<details>
<summary>Reports from other computers</summary>

- A [T14s Gen 6 owner](https://discussion.fedoraproject.org/t/thinkpad-t14s-g6-intel-high-battery-drain-during-suspend-1-3-h-f42/165042) has the same drain: 1.3 % per hour.
- An [Ubuntu report](https://www.mail-archive.com/ubuntu-bugs@lists.ubuntu.com/msg6207020.html) for this model gives 1.3 % with 25.04 and 0.3 % with a 24.04.3 live image. It names the `xe` driver, but its sign (runtime status "unsupported") is absent here.

</details>

### Wake loops

The system log of 8 weeks shows about 8100 very short sleeps in five groups. The computer woke immediately and slept again after
about 11 s, for up to 26 hours. To find the cause of each wake: `journalctl -t lnl-wake` (after `install.sh --lab`).

<details>
<summary>Data</summary>

| Date | Cycles | Cause |
|---|---|---|
| 9 November | 73 or more | Not known. The log starts during the loop |
| 30 November, kernel 6.18 LTS | 550 | `btintel_pcie` returned -16. This is a [known Bluetooth driver error](https://github.com/bluez/bluetooth-next/pull/834) |
| 2 December | 5 | Not known |
| 12 and 13 December, kernel 7.3.7 | 7452 | Not known. The lid was closed. The sleep started correctly, and then an unknown event stopped it |

</details>

### Bluetooth during sleep

It is not necessary to block Bluetooth before sleep. Linux sets the controller to D3hot.
One run with Bluetooth on: 243 s, 100 % in S0i2.2, 20 mWh. This is too short for a power value.

## Hibernation after sleep

![Battery use of sleep only, and of sleep with hibernation after 2 hours](hibernate.svg)

One cycle costs 150 to 180 mWh. Thus hibernation uses less than sleep after 35 to 42 minutes (calculated).
The start is slower than a normal start (not measured). EPB stays at 8.

<details>
<summary>Data: one run each</summary>

| Run | Time | Battery | Contains |
|---|---|---|---|
| Hibernation | 99 s | 150 mWh | Write the image, start, read the image |
| Sleep, then hibernation: sleep part | 121 s | 30 mWh | Sleep only |
| Sleep, then hibernation: hibernation part | 84437 s (23.5 h) | 180 mWh | Write the image, 23.5 h off, start, read the image |

At 0.26 W, sleep for 23.5 h would use about 6100 mWh (calculated). The image had 7.3 GiB.

</details>

**You need:**

1. Swap space, and the kernel parameters `resume=` and `resume_offset=`. For a swap file on ext4, the offset is the first `physical_offset` from `filefrag -v`.
2. A time limit. Without it, the computer hibernates only when the battery is almost empty:

   ```ini
   # /etc/systemd/sleep.conf.d/hibernate.conf
   [Sleep]
   HibernateDelaySec=2h
   HibernateOnACPower=no
   ```

3. "Sleep, then hibernate" in the desktop settings. KDE uses normal sleep without a message if hibernation is not available.
4. No program with secret memory (`memfd_secret`). If `/sys/power/disk` shows `[disabled]`, search for `secretmem` in `/proc/*/maps` as root.

> [!CAUTION]
> Hibernation writes the memory to the disk. Without disk encryption, a person with the disk can read this data.
> systemd also writes the EFI variable `HibernateLocation` and removes it after the start.

## Measurement rules

- Do each test two times, in mirrored order. Idle results at EPB 6 are not stable.
- Do not run a monitor program during a test. Keep the display on, at a constant brightness.
- Use runs of 5 minutes or more to compare battery power. The sensor is slow.
- Do not use `last_hw_sleep` for sleeps of more than 71 minutes, because it overflows: a sleep of 5650 s showed 1352 s, and the correct value is 5647 s. The tools use the PMC counters.

## Sources

- [intel-lpmd tuning for Lunar Lake](https://github.com/omacom/omarchy-pkgs/pull/4470): first report of EPP 192 with EPB 8
- [Intel PMT definitions](https://github.com/intel/Intel-PMT/tree/main/xml/LNL)
- [intel_idle.c](https://github.com/torvalds/linux/blob/master/drivers/idle/intel_idle.c): no Lunar Lake table. `intel_idle.table` can change the ACPI values. Not tested
