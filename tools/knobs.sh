#!/usr/bin/env bash
# Compare settings at idle: tools/knobs.sh "epb 6" "epb 15"
# Compare battery power:    SECS=300 tools/knobs.sh "epb 6"   (about 20 minutes)
# Each setting runs twice, in mirrored order, to cancel drift. Default time: 30 s + about 45 s per setting.
# Runs cannot overlap: all of them share one power counter.
cd "$(dirname "$0")/.." || exit 1
L="sudo -n /usr/local/sbin/lnl-lab"
$L restore || { echo "Install the helper first: sudo ./install.sh --lab"; exit 1; }
[ "$(cat /sys/class/power_supply/BAT*/status 2>/dev/null | head -1)" = Discharging ] || { echo "Disconnect the charger."; exit 1; }
trap '$L restore' EXIT
echo "Close all applications. Do not touch the computer. The test starts in 30 seconds."
sleep 30
mkdir -p results; run=$(date +%m%d-%H%M); n=10; files=()
order=(base "$@"); for ((i=$#; i>=0; i--)); do order+=("${order[i]}"); done
for k in "${order[@]}"; do
  $L restore; [ "$k" = base ] || $L set $k || continue
  sleep 3; f="results/$run-$n-${k// /_}.json"; $L snap "${SECS:-20}" > "$f" && files+=("$f"); n=$((n+1))
done
python3 -B tools/decode.py --table "${files[@]}"
