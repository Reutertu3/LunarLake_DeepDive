#!/bin/sh
# Usage: sudo ./uninstall.sh    Remove all installed files and set EPB back to the kernel default (6).
set -eu
[ "$(id -u)" = 0 ] || { echo "ERROR: run as root" >&2; exit 1; }
if [ -x /usr/local/sbin/lnl-lab ]; then /usr/local/sbin/lnl-lab restore || echo "WARNING: restore failed. Reboot to reset the test settings." >&2; fi
rm -f /usr/lib/systemd/system-sleep/lnl-wake-log /etc/sudoers.d/lnl-lab /usr/local/sbin/lnl-lab /etc/udev/rules.d/99-lnl-epb.rules /etc/tmpfiles.d/lnl-epb.conf
rm -f /usr/local/bin/lnl-monitor /usr/local/share/applications/lnl-monitor.desktop /usr/local/share/icons/hicolor/scalable/apps/lnl-monitor.svg
if command -v udevadm >/dev/null; then udevadm control --reload || true; fi
for f in /sys/devices/system/cpu/cpu[0-9]*/power/energy_perf_bias; do
  if [ -w "$f" ]; then echo 6 > "$f"; fi
done
echo "Removed. EPB is 6."
