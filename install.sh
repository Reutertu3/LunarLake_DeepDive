#!/bin/sh
# Usage: sudo ./install.sh          Set EPB 8 now and at each boot (udev rule).
#        sudo ./install.sh --lab    Also install the test helper, a 14-day sudo rule for your user, the wake log
#                                and Lunar Lake Monitor with its menu entry, if the program is available.
# DESTDIR=/path stages the files only (no root, no hardware access).
set -eu
cd "$(dirname "$0")"
D=${DESTDIR:-}
RULE=/etc/udev/rules.d/99-lnl-epb.rules
die() { echo "ERROR: $*" >&2; exit 1; }

case ${1:-} in ''|--lab) ;; *) die "unknown option: $1" ;; esac
if [ -z "$D" ]; then
  [ "$(id -u)" = 0 ] || die "run as root"
  grep -q '^model[[:space:]]*: 189$' /proc/cpuinfo || die "this CPU is not Lunar Lake (model 189)"
  command -v udevadm >/dev/null || die "udevadm not found"
fi

if [ "${1:-}" = --lab ]; then
  U=${LAB_USER:-${SUDO_USER:-}}
  case $U in ''|root|*[!A-Za-z0-9_.-]*) die "no valid user: run with sudo, or set LAB_USER" ;; esac
  [ -x /usr/bin/python3 ] || die "/usr/bin/python3 not found"
  command -v visudo >/dev/null || die "visudo not found: --lab needs sudo"
  T=$(mktemp); trap 'rm -f "$T"' EXIT
  END=$(/usr/bin/python3 -c 'import time; print(time.strftime("%Y%m%d%H%M%SZ", time.gmtime(time.time() + 14*86400)))')
  echo "$U ALL=(root) NOTAFTER=$END NOPASSWD: /usr/local/sbin/lnl-lab" > "$T"
  if ! visudo -cf "$T" >/dev/null 2>&1; then      # sudo-rs has no NOTAFTER: the helper itself stops after 14 days
    sed -i 's/ NOTAFTER=[0-9]*Z//' "$T"
    visudo -cf "$T" >/dev/null || die "this sudo version rejects the rule"
  fi
  mkdir -p "$D/usr/local/sbin" "$D/etc/sudoers.d"
  install -m 755 tools/lnl-lab "$D/usr/local/sbin/lnl-lab"
  install -m 440 "$T" "$D/etc/sudoers.d/lnl-lab"
  if [ -d /usr/lib/systemd/system-sleep ]; then
    mkdir -p "$D/usr/lib/systemd/system-sleep"
    install -m 755 etc/lnl-wake-log "$D/usr/lib/systemd/system-sleep/lnl-wake-log"
  fi
  echo "Installed lnl-lab. The permission for $U expires at $END."
  for B in lnl-monitor gui/target/release/lnl-monitor; do      # release archive, own build
    [ -x "$B" ] || continue
    L=$D/usr/local/share
    mkdir -p "$D/usr/local/bin" "$L/applications" "$L/icons/hicolor/256x256/apps"
    install -m 755 "$B" "$D/usr/local/bin/lnl-monitor"
    install -m 644 etc/lnl-monitor.desktop "$L/applications/lnl-monitor.desktop"
    install -m 644 etc/lnl-monitor.png "$L/icons/hicolor/256x256/apps/lnl-monitor.png"
    rm -f "$L/icons/hicolor/scalable/apps/lnl-monitor.svg"     # icon of an earlier version
    echo "Installed Lunar Lake Monitor. Start it from the application menu."
    break
  done
fi

mkdir -p "$D/etc/udev/rules.d"
install -m 644 etc/99-lnl-epb.rules "$D$RULE"
[ -z "$D" ] || { echo "Staged in $D"; exit 0; }
rm -f /etc/tmpfiles.d/lnl-epb.conf      # file from an earlier version
udevadm control --reload
udevadm trigger --action=change --subsystem-match=cpu
udevadm settle
for f in /sys/devices/system/cpu/cpu[0-9]*/power/energy_perf_bias; do
  [ "$(cat "$f")" = 8 ] || die "$f is $(cat "$f"), not 8"
done
echo "EPB is 8 on all CPUs. The rule applies at each boot."
