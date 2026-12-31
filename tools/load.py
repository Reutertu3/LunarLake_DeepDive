#!/usr/bin/env python3
"""Work done per joule under full load.  load.py SECS CPUS [CPUS...]   e.g. load.py 12 0-3 4-7 0-7"""
import json, multiprocessing as mp, os, subprocess, sys, time, zlib
from decode import touched
SNAP = ['sudo', '-n', '/usr/local/sbin/lnl-lab', 'snap']
DATA = bytes((i * i >> 7 ^ i) & 0xff for i in range(1 << 18))

def worker(cpu, go, stop, n):
    os.sched_setaffinity(0, {cpu}); c = 0
    go.wait()
    while not stop.is_set(): zlib.compress(DATA, 6); c += 1
    n[cpu] = c

def run(cpus, secs):
    go, stop, n = mp.Event(), mp.Event(), mp.Array('q', os.cpu_count())
    ps = [mp.Process(target=worker, args=(c, go, stop, n)) for c in cpus]
    [p.start() for p in ps]; t = time.monotonic(); go.set()
    try: d = json.loads(subprocess.run(SNAP + [str(secs)], capture_output=True, text=True, check=True).stdout)
    finally: stop.set(); [p.join() for p in ps]
    el = time.monotonic() - t; k = '/sys/class/powercap/intel-rapl:0/energy_uj'
    w = (int(d['b']['files'][k]) - int(d['a']['files'][k])) / 1e6 / (d['b']['t'] - d['a']['t'])
    rate = sum(n) * len(DATA) / 1e6 / el
    return rate, w, touched(d)

if __name__ == '__main__':
    secs = int(sys.argv[1])
    for spec in sys.argv[2:]:
        a, _, b = spec.partition('-'); r, w, t = run(range(int(a), int(b or a) + 1), secs)
        print(f'cpus {spec:4} {r:7.1f} MB/s  {w:6.2f} W  {r/w:6.2f} MB/J' + (f'  ** {t} input events **' if t else ''), flush=True); time.sleep(2)
