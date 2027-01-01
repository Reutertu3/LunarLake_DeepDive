#!/usr/bin/env python3
"""Battery use during sleep.  sleep.py SECS   Suspends the computer, wakes it after SECS (60..43200) and shows the result."""
import glob, json, os, re, subprocess, sys, time
LAB = [os.environ['LNL_LAB_CMD']] if 'LNL_LAB_CMD' in os.environ else ['sudo', '-n', '/usr/local/sbin/lnl-lab']      # LNL_LAB_CMD: for tests
BAT = '/sys/class/power_supply/BAT0/'

def rd(p):
    try: return open(p).read().strip()
    except OSError: return ''

def state():
    d = json.loads(subprocess.run(LAB + ['snap', '1'], capture_output=True, text=True, check=True).stdout)['b']['files']
    sub = [int(x) for x in re.findall(r'S0i2\.\d\s+(\d+)', d.get('/sys/kernel/debug/pmc_core/substate_residencies') or '')]
    src = {rd(w + '/name'): int(rd(w + '/active_count') or 0) for w in glob.glob('/sys/class/wakeup/*')}
    return {'wh': int(rd(BAT + 'energy_now')) / 1e6, 'sub': sub, 'src': src, 'gap': time.clock_gettime(time.CLOCK_BOOTTIME) - time.monotonic()}

def report(a, b, full, irq):
    s = b['gap'] - a['gap']; wh = a['wh'] - b['wh']      # BOOTTIME runs during sleep, MONOTONIC does not
    if s < 1: return 'The computer did not sleep.'
    hw = sum(b['sub']) - sum(a['sub'])      # not last_hw_sleep: it overflows after 71 minutes
    share = ', '.join(f'S0i2.{i} {(y - x) / 1e4 / s:.0f} %' for i, (x, y) in enumerate(zip(a['sub'], b['sub'])))
    if hw / 1e4 / s < 90: verdict = 'Problem: something kept the SoC awake during sleep.'
    elif s < 900: verdict = 'Deep sleep works. The sleep was too short to measure the power: use 1800 s.'
    elif wh * 3600 / s <= 0.4: verdict = 'Good: the power is low. The test computer uses 0.24 to 0.28 W.'
    else: verdict = 'The SoC sleeps, but another part uses power. Check the SSD first (refer to README).'
    woke = [n for n, c in b['src'].items() if c > a['src'].get(n, 0)]
    return (f'Slept {s:.0f} s. Deep sleep: {hw / 1e4 / s:.1f} % of the time ({share}).\n'
            f'Battery use: {wh * 3600 / s:.2f} W, {100 * wh / full * 3600 / s:.2f} % per hour ({wh * 1000:.0f} mWh, sensor steps of 10).' + (f' A full battery lasts {full * s / 3600 / wh / 24:.0f} days.' if wh > 0 else '') + '\n'
            f'Woken by: interrupt {irq or "none"}, sources: {", ".join(woke) or "none"}.\n{verdict}')

if __name__ == '__main__':
    if sys.argv[1:] == ['--test']:
        a = {'wh': 30.0, 'sub': [0, 0, 0], 'src': {'x': 1}, 'gap': 5.0}; b = {'wh': 29.8, 'sub': [0, 36e7, 324e7], 'src': {'x': 2}, 'gap': 3605.0}
        r = report(a, b, 50.0, '1'); assert '100.0 %' in r and 'S0i2.2 90 %' in r and '0.20 W, 0.40 % per hour' in r and 'lasts 10 days' in r and 'sources: x' in r and 'Good' in r
        b['sub'] = [0, 0, 36e6]; assert 'Problem' in report(a, b, 50.0, '')
        assert 'did not' in report(a, a, 50.0, ''); sys.exit(print('ok'))
    if len(sys.argv) != 2 or not sys.argv[1].isdigit() or not 60 <= int(sys.argv[1]) <= 43200: sys.exit(__doc__)
    if rd(BAT + 'status') != 'Discharging': sys.exit('Disconnect the charger.')
    subprocess.run(LAB + ['wake', sys.argv[1]], check=True, stdout=subprocess.DEVNULL)
    try:
        a = state(); subprocess.run(['systemctl', 'suspend'], check=True)
        for _ in range(300):
            time.sleep(0.2)
            if time.clock_gettime(time.CLOCK_BOOTTIME) - time.monotonic() - a['gap'] > 1: break
        irq = rd('/sys/power/pm_wakeup_irq'); irq = f'{irq} {rd(f"/sys/kernel/irq/{irq}/actions")}' if irq else ''
        time.sleep(5); b = state()
    finally: subprocess.run(LAB + ['wake', '0'], stdout=subprocess.DEVNULL)      # also if the sleep fails
    print(report(a, b, int(rd(BAT + 'energy_full')) / 1e6, irq))
