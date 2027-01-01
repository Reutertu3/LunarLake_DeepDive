# 🌙 Lunar Lake power optimization on Linux

Decrease the power of Intel Core Ultra 200V (Lunar Lake) computers with two settings:

- **EPB 8** (Energy Performance Bias, default 6) decreases the power while the computer is on. `install.sh` sets it.
- **`nvme.noacpi=1`** (kernel parameter) decreases the power during sleep on some computers. [Test it first](#check-the-ssd).

![Battery power. Sleep: 0.72 W by default, 0.26 W with nvme.noacpi=1. Idle with display on: 2.30 W with EPB 6, 2.12 W with EPB 8](docs/battery.svg)

![SoC power, EPB 6 and EPB 8. Idle: 0.67 and 0.16 W. Light load, display on: 1.18 and 0.75 W. Light load, display off: 1.31 and 0.74 W](docs/soc.svg)

| Range of all runs, charger disconnected | Default | Recommended | Change |
|---|---:|---:|---:|
| Sleep | 0.70–0.74 W | **0.24–0.28 W** | −64 % |
| Battery use during sleep | 1.2–1.3 % per hour | **0.4–0.5 % per hour** | |
| Whole computer at idle, display on | 2.24–2.36 W | **2.10–2.13 W** | −8 % |
| SoC at idle, display on | 0.28–1.04 W | **0.12–0.19 W** | −77 % |
| Time in the deepest idle state (PC10), display on | 0–79 % | **91–94 %** | |
| SoC at a constant light load, display on | 1.13–1.22 W | **0.69–0.81 W** | −36 % |
| SoC at a constant light load, display off | 1.18–1.43 W | **0.61–0.92 W** | −44 % |

> [!NOTE]
> Test computer: ThinkPad T14s Gen 6, Core Ultra 7 258V, Linux 7.4. Results on other models can be different.

![The monitor program shows the parts of the SoC that prevent deep idle](docs/monitor.png)

## How it works

The SoC can enter PC10 only when all its parts permit it. At EPB 6, the LP-E core cluster often does not.

| | EPB 6 (default) | EPB 8 |
|---|---|---|
| LP-E core cluster | Awake for up to 1000 ms in each second | Awake for about 50 ms in each second |
| PC10 | 0 to 79 % of the time | 91 to 94 % of the time |
| SoC power at idle | 0.28 to 1.04 W | **0.12 to 0.19 W** |

In PC10, the USB controller sets the depth: S0i2.2 (deepest) when it is off, S0i2.0 (lightest) when it is on.

## Quick start

```sh
sudo ./install.sh      # set EPB 8 now and at each boot
sudo ./uninstall.sh    # remove all files and changes
```

You need Linux with udev. The script installs one udev rule. The rule has no effect on other CPU models.

## Recommended settings

| Setting | Value | Reason |
|---|---|---|
| Idle governor | `menu` | `nap` used 1.6 times and `teo` 2.6 times the idle power of `menu` |
| TLP: `CPU_ENERGY_PERF_POLICY_ON_BAT` | `power` | Most work per joule at full load. Use `balance_power` for more speed |
| TLP: `X_FORCE_EPB` | Do not set | TLP replaces the EPB value |
| TLP: `USB_ALLOWLIST` | ID of the built-in camera | Refer to the subsequent text |

**Check the camera.** TLP keeps each USB device awake that has an input interface. Some built-in cameras have one.
One awake device prevents the two deepest platform states. With all built-in USB devices awake, the battery power
was about 0.3 W higher (2.7 W, not 2.4 W). The monitor program shows these devices.
Add the ID to a file in `/etc/tlp.d/`, for example `USB_ALLOWLIST="30c9:00f3"`. Then run `sudo tlp start`.

### Check the SSD

The firmware can tell Linux to shut the SSD down for each sleep. On the test computer, the firmware
has no power switch for the SSD port. The SSD then uses more power than in its own low-power state.

1. Look for this message: `journalctl -k -b -g "simple suspend"`. If there is no message, you do not need the parameter.
2. Save your work. Add `nvme.noacpi=1` to the kernel command line for one start only.
3. Make sure that the computer wakes correctly: `python3 -B tools/sleep.py 60`
4. Measure two times with the parameter and two times without it: `python3 -B tools/sleep.py 1800`
5. Keep the parameter only if the power is lower. On some computers it is higher.

`tools/sleep.py` needs the helper from the next section. Refer to [the findings](docs/findings.md#sleep-s2idle)
and the [report to Lenovo](docs/lenovo-report.md).

### Hibernate after a long sleep

Sleep uses about 0.26 W. Hibernation uses less than sleep after about 40 minutes. In one test, 23.5 hours of hibernation used 180 mWh.
systemd can change from sleep to hibernation after a time limit. Refer to [the instructions](docs/findings.md#hibernation-after-sleep).

## Monitor program

Download `lnl-monitor-*.tar.gz` from [Releases](https://github.com/Reutertu3/LunarLake_DeepDive/releases/latest). It works on
x86-64 distributions with glibc 2.36 or later (for example Debian 12, Ubuntu 24.04, Fedora 37) and a Wayland or X11 desktop.

```sh
tar xf lnl-monitor-*.tar.gz && cd lnl-monitor-*/
sudo ./install.sh --lab     # EPB 8, root helper, permission for 14 days. Needs Python 3 and sudo
./lnl-monitor
```

To build it: `cargo run --release --manifest-path gui/Cargo.toml` (needs a current Rust version).

- **Overview**: SoC map, power, idle states, awake USB devices.
- **Registers**: decoded values of 25 registers.
- **Settings**: temporary changes, and one button for the recommended values. *Cancel all changes* or a restart removes
  them. The page also shows which settings stay after a restart, and gives the commands for the others.

**LP-E cores only** (`sudo lnl-lab set lpe on`) lets the P-cores sleep while you use the computer. SoC power decreased
from 1.92 W to 1.55 W with an active screen. Work that uses all cores becomes about 46 % slower. A restart cancels it.

The monitor itself wakes the SoC. Use the command-line tools to compare settings.

## Measure

1. Install the helper: `sudo ./install.sh --lab`
2. Set the screen so that it does not dim or turn off.
3. Disconnect the charger and close all applications.
4. Start a test, for example `tools/knobs.sh "epb 6"`.
5. Do not touch the computer until the table shows.

The tools run without root. They call the root helper `lnl-lab`, which has a fixed command list.

| Tool | Function |
|---|---|
| [`tools/knobs.sh`](tools/knobs.sh) | Compares settings at idle |
| [`tools/light.py`](tools/light.py) | Compares settings at a constant light load |
| [`tools/load.py`](tools/load.py) | Measures work per joule at full load |
| [`tools/sleep.py`](tools/sleep.py) | Measures the battery use during sleep |
| [`tools/charts.py`](tools/charts.py) | Draws the graphs and the block diagram |
| [`tools/decode.py`](tools/decode.py) | Shows what prevents deep idle and what wakes the SoC |
| [`tools/lnl-lab`](tools/lnl-lab) | Root helper. Changes only the settings in its list |

`sudo lnl-lab restore` or a restart cancels all test settings.

## More information

- [Lunar Lake architecture](docs/LunarLake.md): block diagram, cores, variants, power states
- [Findings](docs/findings.md): all measurements
- [Registers](docs/registers.md): all registers that the scan found, with their function and test result
- [Undervolting](docs/undervolt.md): locked on the test computer

## License

[MIT](LICENSE), with these exceptions:
`tools/pmt/` contains telemetry definitions from [Intel-PMT](https://github.com/intel/Intel-PMT) (Apache License 2.0).
`gui/assets/` contains the Figtree font (SIL Open Font License).
