#!/usr/bin/env python3
"""Decode 'lnl-lab snap' JSON with Intel's Lunar Lake PMT definitions.  
  decode.py FILE...          full report
  decode.py --table FILE...  one line for each file
  decode.py --test           self-check
"""
import base64, json, os, re, sys, xml.etree.ElementTree as ET
HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'pmt')
DEFS = {'0x3072005': 'lnla0_0r5_aggregator.xml', '0x3072105': 'lnla0_1r5_aggregator.xml'}
ln = lambda t: t.split('}')[-1]

def fields(guid):
    s = open(os.path.join(HERE, DEFS[guid])).read()
    s = re.sub(r'<!DOCTYPE.*?\]>', '', s, flags=re.S).replace('&otherfile;', '')
    for g in ET.fromstring(s.encode()).iter():
        if ln(g.tag) == 'SampleGroup':
            for x in g:
                if ln(x.tag) == 'sample':
                    c = {ln(q.tag): q.text for q in x}
                    yield f"{g.get('sampleID')}:{x.get('name')}", int(g.get('sampleID')), int(c['lsb']), int(c['msb'])

def bits(raw, q, lo, hi): return int.from_bytes(raw[q*8:q*8+8], 'little') >> lo & (1 << hi - lo + 1) - 1

def decode(d):
    a, b = d['a'], d['b']; dt = b['t'] - a['t']; out = {}
    for guid in DEFS:
        if not a['pmt'].get(guid): continue
        A, B = (base64.b64decode(x['pmt'][guid]) for x in (a, b))
        for n, q, lo, hi in fields(guid):
            if q*8 + 8 <= len(B): out[n] = ((bits(B, q, lo, hi) - bits(A, q, lo, hi)) % (1 << hi - lo + 1), bits(B, q, lo, hi))
    return dt, out

def touched(d):
    """Keyboard and touchpad interrupts during a snap. Non-zero: someone used the computer."""
    c = lambda s: sum(sum(int(x) for x in l.split()[1:] if x.isdigit()) for l in s['files']['/proc/interrupts'].splitlines()
                      if 'i8042' in l or re.search(r'intel-gpio.*[A-Z0-9]{4,}:\d\d', l))
    return c(d['b']) - c(d['a'])

def table(paths):
    print(f'{"file":34}{"SoC W":>7}{"PC10 %":>8}{"S0i2.2 %":>10}{"battery W":>11}  EPP/EPB, warnings')
    for path in paths:
        d = json.load(open(path)); a, b = d['a'], d['b']; F = b['files']
        w = [int(x[0])/1e6 for x in d['bat'] if x[0]]; w = w[6:] if len(w) > 12 else w  # slow sensor: drop the first minute
        e = '/sys/class/powercap/intel-rapl:0/energy_uj'
        soc = (int(F[e]) - int(a['files'][e])) / 1e6 / (b['t'] - a['t'])
        pc = 100 * (b['msr']['0x632'] - a['msr']['0x632']) / (b['msr']['0x10'] - a['msr']['0x10'])
        s2 = lambda s: int((re.search(r'S0i2\.2\s+(\d+)', s['files'].get('/sys/kernel/debug/pmc_core/substate_residencies') or '') or [0, 0])[1])
        deep = (s2(b) - s2(a)) / 1e4 / (b['t'] - a['t'])
        epp, epb = F['/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference'], F['/sys/devices/system/cpu/cpu0/power/energy_perf_bias']
        bad = [t for t, x in (('COMPUTER USED', touched(d)), ('BRIGHTNESS CHANGED', len({x[1] for x in d['bat']}) > 1), ('ON CHARGER', d['ac'] == '1')) if x]
        print(f'{os.path.basename(path)[:33]:34}{soc:7.3f}{pc:8.1f}{deep:10.1f}{sum(w)/len(w) if w else 0:11.2f}  {epp}/{epb} {" ".join(bad)}')

def report(path):
    d = json.load(open(path)); a, b = d['a'], d['b']; dt, p = decode(d)
    print(f'\n##### {os.path.basename(path)}  {dt:.1f} s  AC={d["ac"]}')
    f = lambda k: (int(b['files'][k]) - int(a['files'][k])) if a['files'].get(k) and b['files'].get(k) else None
    for k in sorted(a['files']):
        if k.endswith('energy_uj') and f(k) is not None: print(f'  {f(k)/dt/1e6:7.3f} W  {k.split("/")[-2]}')
    tsc = (b['msr']['0x10'] or 0) - (a['msr']['0x10'] or 0)
    if tsc: print('  ' + '  '.join(f'{n} {100*(b["msr"][r]-a["msr"][r])/tsc:.1f}%' for n, r in (('PC2','0x60d'),('PC6','0x3f9'),('PC10','0x632')) if a['msr'][r] is not None))
    w = [int(x[0])/1e6 for x in d['bat'] if x[0]]; br = {x[1] for x in d['bat']}
    if w: print(f'  battery {sum(w)/len(w):.2f} W mean (min {min(w):.2f}, max {max(w):.2f}); brightness {sorted(br, key=str)}' + ('  ** BRIGHTNESS CHANGED **' if len(br) > 1 else ''))
    for title, pat, unit in (('blocked (ms per second)', 'PREVENT_', 1/dt), ('wake reasons (per second)', 'WAKE_REASON|WAKE_REFCNT', 1/dt)):
        r = sorted(((v[0]*unit, n) for n, v in p.items() if re.search(pat, n) and v[0]), reverse=True)
        print(' ', title); [print(f'    {x:9.1f}  {n}') for x, n in r[:14]]
    print('  rail voltage at end: ' + ', '.join(f'{n.split("_")[-1]} {(49+v[1])*0.005 if v[1] else 0:.3f} V' for n, v in p.items() if ':VID_' in n))

def test():
    raw = bytearray(744); raw[5*8+4:5*8+8] = (7).to_bytes(4, 'little')
    e = lambda r: base64.b64encode(bytes(r)).decode()
    d = {'a': {'t': 0, 'pmt': {'0x3072105': e(bytes(744))}}, 'b': {'t': 1, 'pmt': {'0x3072105': e(raw)}}}
    p = decode(d)[1]
    assert p['5:PREVENT_PKGC6_GT'] == (7, 7) and sum(v[0] for v in p.values()) == 7
    d['a'], d['b'] = d['b'], d['a']; assert decode(d)[1]['5:PREVENT_PKGC6_GT'][0] == 2**32 - 7   # wraparound
    print('ok')

if __name__ == '__main__':
    if sys.argv[1:] == ['--test']: test()
    elif sys.argv[1:2] == ['--table']: table(sys.argv[2:])
    elif sys.argv[1:]: [report(p) for p in sys.argv[1:]]
    else: sys.exit(__doc__)
