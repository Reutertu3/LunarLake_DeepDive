# CLAUDE.md

General repository for Lunar Lake (Core Ultra 200V) power optimization on Linux.

## Layout

- `install.sh`, `uninstall.sh`: POSIX sh, for all distributions. `DESTDIR` stages files without root.
- `etc/99-lnl-epb.rules`: the only permanent change of a setting (EPB 8).
- `tools/lnl-lab`: root helper with a fixed command list. The sudo rule trusts it. Keep it small.
- `tools/knobs.sh`, `tools/load.py`, `tools/decode.py`: run without root and call the helper.
- `tools/light.py`: compares settings at a constant light load.
- `gui/`: "Lunar Lake Monitor", command `lnl-monitor` (Rust, egui). `src/data.rs` reads and decodes, `src/registers.rs` decodes MSRs, `src/main.rs` draws, `src/tray.rs` is the tray icon with the quick settings.
  `assets/icon.txt` (48 × 48) and `assets/tray.txt` (22 × 22) are the pixel maps of the icons. `tools/charts.py` makes `etc/lnl-monitor.svg` from `icon.txt`. `install.sh --lab` installs the program, `etc/lnl-monitor.desktop` and the icon.
  The *Sleep* page contains and runs `tools/sleep.py`. Texts in the program: say what a setting does. Do not show our measurements. `LNL_LAB_CMD` replaces the helper in tests. The fields in `assets/pmt.tsv` come from `tools/pmt/`.
- `tools/sleep.py`: suspends the computer and measures the battery use. `etc/lnl-wake-log`: systemd hook, logs each wake.
- `tools/charts.py`: draws `docs/battery.svg`, `docs/soc.svg`, `docs/hibernate.svg` and `docs/lunarlake.svg` (block diagram). Do not use mermaid or emojis. Add new runs there and in `docs/findings.md`.
- `.github/workflows/build.yml`: checks and builds each push. A `v*` tag makes a release with the text from `docs/release-notes.md`. Before a tag, update this file and the version in `gui/Cargo.toml`.
- `docs/`: findings, register list, architecture (`LunarLake.md`), report to Lenovo. `results/`: raw data, not in git.

## Rules

- Scope: SoC registers, firmware interfaces and kernel settings. Do not tune or discuss applications.
- Do not modify the BIOS. Do not write firmware variables.
- Do not add a general MSR write to `lnl-lab`. Add one named, range-checked setting that `restore` can cancel.
- Do not put personal data in the repository: user names, paths, process lists, serial numbers, disk IDs.
- The user runs all `sudo` commands, except `sudo -n lnl-lab`.
- Write documents in ASD-STE100 style: short sentences, active voice, one instruction in each sentence.

## Measurement

- Change one setting at a time. Compare settings that differ in one value only.
- Run mirrored order (A-B-B-A). Do not run measurements in parallel.
- Reject a run if `decode.py --table` shows a warning.
- Write "not tested" for a claim without data. Give all runs, not only the best run.

## Checks

    sh -n install.sh; sh -n uninstall.sh; bash -n tools/knobs.sh
    python3 -B tools/decode.py --test; python3 -B tools/sleep.py --test; sh -n etc/lnl-wake-log
    (cd gui && cargo test && cargo clippy -- -D warnings)
    udevadm verify etc/99-lnl-epb.rules
    DESTDIR=$(mktemp -d) LAB_USER=test ./install.sh --lab

## Open items

1. Sleep: `nvme.noacpi=1` decreases 0.73 W to 0.26 W (confirmed). The last 0.26 W is not Wi-Fi, *Always On USB* or the keyboard light. Next: one 2-hour sleep on battery with Bluetooth on (`suspend-then-hibernate` is active on the test computer), then the wake loops. Find the cause of the wake loops with `journalctl -t lnl-wake`.
2. Built-in USB sleep, 5-minute runs: `SECS=300 tools/knobs.sh "usb on"`. The first result is about 0.3 W.
3. `lpe on`: battery power in long runs. Then select an automatic method for battery use.
4. `iwlmld power_scheme=3`.
5. `intel_idle.table` values. Low priority: PC10 is already 94 %.

Closed, do not repeat: undervolt, governors (`menu` is best), timer slack, lazy RCU, C1 and package demotion, race to halt, `hwpboost`, system services on LP-E cores, EPB 15, HFI and HWP interrupts, fabric limit, clock limits.
