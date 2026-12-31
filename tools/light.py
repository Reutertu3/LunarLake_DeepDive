#!/usr/bin/env python3
"""SoC power for a fixed light load: 3 tasks, each does the same work 60 times in a second.
light.py SECS SETTING...   SETTING: "cpus 4-7", "slack 4000" (timer slack in us) or a 'lnl-lab set' argument, e.g. "governor teo"
Each setting runs twice, in mirrored order. Lower power is better, because the work is constant."""
import ctypes, glob, json, multiprocessing as mp, os, subprocess, sys, time, zlib
from decode import touched
LAB = ['sudo', '-n', '/usr/local/sbin/lnl-lab']
DPMS = glob.glob('/sys/class/drm/card*-eDP-*/dpms')
DATA = bytes((i * i >> 7 ^ i) & 0xff for i in range(1 << 15))
RAPL = '/sys/class/powercap/intel-rapl:0/energy_uj'

def display(): return any(open(p).read().strip() == 'On' for p in DPMS)

def task(cpus, slack, phase, stop, out):
    ctypes.CDLL(None).prctl(29, ctypes.c_ulong(slack * 1000))              # PR_SET_TIMERSLACK, ns
    os.sched_setaffinity(0, cpus); t = time.monotonic() + phase; took = []
    while not stop.is_set():
        t += 1 / 60; time.sleep(max(0, t - time.monotonic()))
        zlib.compress(DATA, 6); took.append(time.monotonic() - t)      # delay from the planned start to the end
    took.sort(); out.put((len(took), took[len(took) * 95 // 100] * 1e3))

def run(setting, secs):
    cpus, slack = set(range(os.cpu_count())), 50; subprocess.run(LAB + ['restore'], stdout=subprocess.DEVNULL, check=True)
    k, _, v = setting.partition(' ')
    if k == 'slack': slack = int(v)
    elif k == 'cpus': a, _, b = v.partition('-'); cpus = set(range(int(a), int(b or a) + 1))
    elif k != 'base': subprocess.run(LAB + ['set', k, v], stdout=subprocess.DEVNULL, check=True)
    stop, out = mp.Event(), mp.Queue()
    ps = [mp.Process(target=task, args=(cpus, slack, i * 0.002, stop, out)) for i in range(3)]
    [p.start() for p in ps]; time.sleep(1); t0 = time.monotonic()
    try: d = json.loads(subprocess.run(LAB + ['snap', str(secs)], capture_output=True, text=True, check=True).stdout)
    finally: stop.set()
    r = [out.get() for _ in ps]; [p.join() for p in ps]
    a, b = d['a'], d['b']; w = (int(b['files'][RAPL]) - int(a['files'][RAPL])) / 1e6 / (b['t'] - a['t'])
    pc10 = 100 * (b['msr']['0x632'] - a['msr']['0x632']) / (b['msr']['0x10'] - a['msr']['0x10'])
    return w, pc10, max(x[1] for x in r), sum(x[0] for x in r) / (time.monotonic() - t0 + 1), touched(d)

if __name__ == '__main__':
    secs, s = int(sys.argv[1]), ['base'] + sys.argv[2:]
    was = display(); print('Display is', 'on' if was else 'off')
    print('setting              SoC W  PC10 %  95 % done in ms  tasks/s')
    try:
        for x in s + s[::-1]:
            w, p, ms, n, t = run(x, secs); print(f'{x:20} {w:5.2f}  {p:6.1f}  {ms:15.1f}  {n:7.0f}' + (f'  ** {t} input events **' if t else '') + ('  ** display changed **' if display() != was else ''), flush=True)
    finally: subprocess.run(LAB + ['restore'], stdout=subprocess.DEVNULL)
