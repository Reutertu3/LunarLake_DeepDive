<div align="center">

<img src="etc/lnl-monitor.svg" alt="Pixel drawing of the Lunar Lake chip" width="128">

# Lunar Lake power optimization on Linux

Longer battery life for Intel Core Ultra 200V computers, with measured results.

[![Build](https://github.com/Reutertu3/LunarLake_DeepDive/actions/workflows/build.yml/badge.svg)](https://github.com/Reutertu3/LunarLake_DeepDive/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/Reutertu3/LunarLake_DeepDive?color=0068b5)](https://github.com/Reutertu3/LunarLake_DeepDive/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-0068b5)](LICENSE)

[Test setup](#test-setup) | [Quick start](#quick-start) | [Results](#results) | [Sleep](#sleep) | [Settings](#recommended-settings) | [Monitor](#lunar-lake-monitor) | [Measure](#measure) | [Documents](#documents)

</div>

## Test setup

All results come from one computer. Other models can give different results.

| Part | Data |
|---|---|
| Computer | Lenovo ThinkPad T14s Gen 6, BIOS 1.17 (N4IET31W) |
| Processor | Intel Core Ultra 7 258V: 4 P-cores, 4 LP-E cores, 32 GB LPDDR5X-8533 |
| SSD | Lexar NM790, 2 TB, firmware 18950 |
| Battery, display | 57 Wh, 1920 × 1200 |
| System | Arch Linux with CachyOS kernel 7.4, KDE Plasma 6.8, TLP 1.12 alpha |
| Conditions | Charger disconnected, constant brightness. Two or more runs for each value in the bar charts, one run for long hibernation |

## Quick start

```sh
sudo ./install.sh      # set EPB 8 now and at each boot
sudo ./uninstall.sh    # remove all files and changes
```

You need Linux with udev. The script installs one udev rule, which has no effect on other CPU models.

**EPB (Energy Performance Bias)** is a processor setting from 0 (performance) to 15 (maximum saving). At 8 (default: 6), the
low-power cores sleep more between small tasks, and the full chip can rest.

| Change | Effect | How |
|---|---|---|
| **EPB 8** (default: 6) | Idle: SoC −77 %, whole computer −8 % | `install.sh` |
| **`nvme.noacpi=1`** | Sleep: −64 % on the test computer | Kernel parameter. [Test it first](#check-the-ssd) |
| **Hibernation after 2 hours** | One day with the lid closed: 1 % of the battery, not 11 % (calculated) | [systemd setting](#sleep-with-hibernation) |

## Results

![Battery power. Sleep: 0.72 W by default, 0.26 W with nvme.noacpi=1. Idle with display on: 2.30 W with EPB 6, 2.12 W with EPB 8](docs/battery.svg)

![SoC power, EPB 6 and EPB 8. Idle: 0.67 and 0.16 W. Light load, display on: 1.18 and 0.75 W. Light load, display off: 1.31 and 0.74 W](docs/soc.svg)

**Why EPB 8 helps:** the SoC can enter its deepest idle state (PC10) only when all its parts permit it. At EPB 6, the LP-E core
cluster is often awake. At EPB 8, it sleeps, and PC10 increases from 0–79 % to 91–94 % of the time.

[Findings](docs/findings.md) contains all runs.

## Sleep

### Sleep with hibernation

![Battery use, calculated from measured values. After one day, sleep only uses 6.2 Wh (11 % of the battery). Sleep with hibernation after 2 hours uses 0.7 Wh (1 %). Hibernation uses less than sleep after 42 minutes](docs/hibernate.svg)

Sleep wakes quickly, but always uses power. Hibernation uses almost no power, but starts slowly. Use the two together:

```ini
# /etc/systemd/sleep.conf.d/hibernate.conf
[Sleep]
HibernateDelaySec=2h
HibernateOnACPower=no
```

Then select "sleep, then hibernate" in the desktop settings. You also need [swap space and two kernel parameters](docs/findings.md#hibernation-after-sleep).

> [!CAUTION]
> Hibernation writes the memory to the disk. Without disk encryption, a person with the disk can read this data.

### Check the SSD

Some firmware tells Linux to shut the SSD down for each sleep, but cannot remove its power. The SSD then uses more power than
in its own low-power state. Refer to [the cause](docs/findings.md#sleep-s2idle) and the [report to Lenovo](docs/lenovo-report.md).

1. Run `journalctl -k -b -g "simple suspend"`. If there is no message, you do not need the parameter.
2. Save your work. Add `nvme.noacpi=1` to the kernel command line for one start only.
3. [Install the helper](#measure). Make sure that the computer wakes correctly: `tools/sleep.py 60`, or the *Sleep* page of the [monitor](#lunar-lake-monitor)
4. Run `tools/sleep.py 1800` two times with the parameter and two times without it. Keep it only if the power is lower.

## Recommended settings

| Setting | Value | Reason |
|---|---|---|
| Idle governor | `menu` | `nap` used 1.6 times and `teo` 2.6 times the idle power |
| TLP: `CPU_ENERGY_PERF_POLICY_ON_BAT` | `power` | Most work per joule at full load. For more speed: `balance_power` |
| TLP: `X_FORCE_EPB` | Do not set | TLP replaces the EPB value |
| TLP: `USB_ALLOWLIST` | ID of the built-in camera, for example `"30c9:00f3"` | TLP can keep the camera awake. This prevents the two deepest platform states and costs about 0.3 W |

## Lunar Lake Monitor

![Lunar Lake Monitor at idle: processor 0.23 W, in deep idle 81 % of the time, whole laptop 1.95 W](docs/monitor.png)

Download `lnl-monitor-*.tar.gz` from [Releases](https://github.com/Reutertu3/LunarLake_DeepDive/releases/latest).
You need an x86-64 distribution with glibc 2.36 or later, Python 3, sudo, and a Wayland or X11 desktop.

```sh
tar xf lnl-monitor-*.tar.gz && cd lnl-monitor-*/
sudo ./install.sh --lab     # EPB 8, program, root helper, permission for 14 days
```

Start *Lunar Lake Monitor* from the application menu.
Release 0.1.0 does not have the menu entry, the tray icon and the *Sleep* page. Build the program to get them.

It shows the SoC map, power, idle states, awake USB devices and 25 registers. The *Sleep* page checks the sleep settings
and measures the battery use during sleep. The program can also change settings temporarily.
*Cancel all changes* or a restart removes them.

**Tray:** *To tray* closes the window and stops the readings. Right-click the tray icon for the quick power settings.
`lnl-monitor tray` starts without a window. GNOME needs an extension for tray icons, for example AppIndicator.

**Build:** `cargo build --release --manifest-path gui/Cargo.toml`, then `sudo ./install.sh --lab`

## Measure

1. Install the helper: `sudo ./install.sh --lab`
2. Disconnect the charger. Close all applications. Keep the display on.
3. Start a test, for example `tools/knobs.sh "epb 6"`. Do not touch the computer until the table shows.

`sudo lnl-lab restore` or a restart cancels all test settings.

<details>
<summary><b>All tools</b></summary>

The tools run without root. They call the root helper `lnl-lab`, which changes only the settings in its list.

| Tool | Function |
|---|---|
| [`knobs.sh`](tools/knobs.sh) | Compares settings at idle |
| [`light.py`](tools/light.py) | Compares settings at a constant light load |
| [`load.py`](tools/load.py) | Measures work per joule at full load |
| [`sleep.py`](tools/sleep.py) | Measures the battery use during sleep |
| [`decode.py`](tools/decode.py) | Shows what prevents deep idle and what wakes the SoC |
| [`charts.py`](tools/charts.py) | Draws the graphs and the block diagram |
| [`lnl-lab`](tools/lnl-lab) | Root helper |

</details>

## Documents

- [Architecture](docs/LunarLake.md): block diagram, cores, variants, power states
- [Findings](docs/findings.md): all measurements
- [Registers](docs/registers.md): all registers that the scan found, with function and test result
- [Undervolting](docs/undervolt.md): locked on the test computer

## License

[MIT](LICENSE). `tools/pmt/` contains definitions from [Intel-PMT](https://github.com/intel/Intel-PMT) (Apache License 2.0).
`gui/assets/` contains the Figtree font (SIL Open Font License).

Intel and the Intel logo are trademarks of Intel Corporation. This project has no connection with Intel.
