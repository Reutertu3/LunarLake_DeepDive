#!/usr/bin/env python3
"""Draws docs/battery.svg and docs/soc.svg from the runs in docs/findings.md, docs/hibernate.svg, the block diagram docs/lunarlake.svg and the icon etc/lnl-monitor.svg.  charts.py [--dark]   (--dark: only the dark colors)"""
import re, sys
from pathlib import Path
CHARTS = {   # file: title, axis maximum, axis step, {group: [(setting, runs in watts)]}; the second setting is the recommended one
    'battery': ('Battery power of the whole computer', 2.5, 0.5, {
        'Sleep, 30-minute runs': [('Default', [.74, .72, .72, .70, .74]), ('nvme.noacpi=1', [.24, .28])],
        'Idle, display on, 5-minute runs': [('EPB 6 (default)', [2.24, 2.36]), ('EPB 8', [2.10, 2.13])]}),
    'soc': ('SoC power', 1.5, 0.5, {
        'Idle, display on': [('EPB 6 (default)', [.60, .89, .28, .49, 1.04, .67, .78, .60]), ('EPB 8', [.13, .16, .17, .12, .17, .19])],
        'Light load, display on': [('EPB 6 (default)', [1.13, 1.22]), ('EPB 8', [.81, .69])],
        'Light load, display off': [('EPB 6 (default)', [1.33, 1.18, 1.43, 1.31]),
                                    ('EPB 8', [.71, .75, .74, .79, .66, .61, .75, .83, .92, .70, .73, .71, .82, .64])]})}
LIGHT = dict(bg='#ffffff', ink='#1f2328', muted='#59636e', grid='#d8dee4', b0='#b6bec8', b1='#2a78d6', d0='#59636e', d1='#0b3f7d',
             tile='#f3f5f8', part='#e1e6ec', cpu='#cfe2fa', mem='#c9ebdc', wire='#8b96a3')
DARK = dict(bg='#0d1117', ink='#f0f6fc', muted='#9198a1', grid='#2b3138', b0='#59626d', b1='#2f7fdd', d0='#c4ccd5', d1='#cfe4ff',
            tile='#161c24', part='#2a323c', cpu='#1d4170', mem='#17503d', wire='#6b7683')
X0, X1, W = 170, 610, 760

def css(c):
    return (f".bg{{fill:{c['bg']}}}text{{fill:{c['ink']}}}.m{{fill:{c['muted']}}}.g{{stroke:{c['grid']}}}.wire{{stroke:{c['wire']}}}" +
            ''.join(f'.{k}{{fill:{c[k]}}}' for k in ('tile', 'part', 'cpu', 'mem')) +
            ''.join(f".b{i}{{fill:{c[f'b{i}']}}}.d{i}{{fill:{c[f'd{i}']};stroke:{c['bg']}}}" for i in (0, 1)) +
            ''.join(f'.l{i}{{fill:none;stroke-width:2.5;stroke-linejoin:round;stroke:{c[k]}}}' for i, k in enumerate(('d0', 'b1'))))

def mean(v): return sum(v) / len(v) + 1e-9      # 1.175 becomes 1.18, as in the tables

def svg(title, top, step, groups, dark=False):
    x = lambda w: X0 + (X1 - X0) * w / top
    y, body, spans = 78, [], []
    for name, rows in groups.items():
        body.append(f'<text x="20" y="{y}" class="h">{name}</text>'); y += 12; first = y
        for i, (label, runs) in enumerate(rows):
            m = mean(runs); note = f'{m:.2f} W' + (f' ({100 * (m / mean(rows[0][1]) - 1):.0f} %)'.replace('-', '−') if i else '')
            body.append(f'<text x="{X0 - 12}" y="{y + 15}" text-anchor="end">{label}</text>'
                        f'<path class="b{i}" d="M{X0} {y + 3}H{x(m) - 4:.1f}q4 0 4 4v6q0 4 -4 4H{X0}z"/>' +
                        ''.join(f'<circle class="d{i}" cx="{x(r):.1f}" cy="{y + 10}" r="4.5"/>' for r in sorted(runs)) +
                        f'<text x="{X1 + 24}" y="{y + 15}" class="v">{note}</text>'); y += 26
        spans.append((first, y - 3)); y += 26
    bottom = y - 30
    ticks = ''.join(f'<path class="g" d="{"".join(f"M{x(t):.1f} {a}V{b}" for a, b in spans)}"/><text class="m" x="{x(t):.1f}" y="{bottom + 18}" text-anchor="middle">{t:g} W</text>'
                    for t in (step * i for i in range(round(top / step) + 1)))
    return frame(W, bottom + 32, title, 'Bar: mean. Dot: one run. Lower is better.', ticks + ''.join(body), dark)

def frame(w, h, title, sub, body, dark):
    style = css(DARK) if dark else css(LIGHT) + '@media(prefers-color-scheme:dark){' + css(DARK) + '}'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="{title}">'
            f'<style>text{{font:13px system-ui,"Segoe UI",Helvetica,Arial,sans-serif}}.t{{font-size:17px;font-weight:600}}.h,.v{{font-weight:600}}.d0,.d1{{stroke-width:1.5}}.wire{{stroke-width:3}}{style}</style>'
            f'<rect class="bg" width="{w}" height="{h}" rx="8"/><text x="20" y="30" class="t">{title}</text>'
            f'<text x="20" y="50" class="m">{sub}</text>{body}</svg>\n')

def hibernate(dark=False, sleep=.26, cycle=.18, delay=2, full=57.4):     # W, Wh for one hibernation cycle, h, Wh. Runs: docs/findings.md
    out = []
    def panel(x0, title, hours, top, xstep, ystep, labels):
        x = lambda h: x0 + 350 * h / hours
        y = lambda e: 300 - 200 * e / top
        out.append(f'<text x="{x0}" y="82" class="h">{title}</text>')
        for i in range(int(top / ystep) + 1):
            out.append(f'<path class="g" d="M{x0} {y(i * ystep):.1f}h350"/><text class="m" x="{x0 - 8}" y="{y(i * ystep) + 4.5:.1f}" text-anchor="end">{i * ystep:g}{" Wh" if i else ""}</text>')
        for h in range(0, hours + 1, xstep):
            out.append(f'<text class="m" x="{x(h):.1f}" y="320" text-anchor="middle">{h} h</text>')
        both = sleep * delay + cycle
        for i, line in enumerate(([(0, 0), (hours, sleep * hours)], [(0, 0), (delay, sleep * delay), (delay, both), (hours, both)])):
            out.append(f'<path class="l{i}" d="M{"L".join(f"{x(h):.1f} {y(e):.1f}" for h, e in line)}"/>')
        for h, e, anchor, bold, text in labels:
            out.append(f'<text x="{x(h):.1f}" y="{y(e):.1f}" text-anchor="{anchor}" class="{("n", "v")[bold]}">{text}</text>')
        return x, y
    day = [sleep * 24, sleep * delay + cycle]
    note = [f'{e:.1f} Wh, {100 * e / full:.0f} % of the battery' for e in day]
    panel(64, 'One day', 24, 7, 6, 2, [(16.5, 5.35, 'end', 1, 'Sleep only'), (16.5, 4.75, 'end', 0, note[0]),
                                       (24, 1.62, 'end', 1, 'With hibernation'), (24, 1.02, 'end', 0, note[1])])
    equal = delay + cycle / sleep
    x, y = panel(500, 'The first 4 hours', 4, 1.25, 1, .5, [(3.7, 1.06, 'end', 1, 'Sleep only'), (4, .57, 'end', 1, 'With hibernation'),
        (delay - .08, .6, 'end', 0, 'Hibernation starts'), (equal - .08, .77, 'end', 0, f'Equal after {60 * cycle / sleep:.0f} more minutes')])
    out.append(f'<circle class="d1" cx="{x(equal):.1f}" cy="{y(sleep * equal):.1f}" r="5"/>')
    return frame(880, 340, 'Battery use: sleep only, and hibernation after 2 hours', f'Calculated from measured values: {sleep} W during sleep, {1000 * cycle:.0f} mWh for one hibernation with the next start. Lower is better.', ''.join(out), dark)

def diagram(dark=False):
    out = []
    def box(kind, x, y, w, h, *lines, left=False):     # the first line is bold; left: a frame with its title at the top left
        assert all(len(t) * 7.4 < w - 8 for t in lines), f'text too wide: {lines}'
        out.append(f'<rect class="{kind}" x="{x:g}" y="{y}" width="{w:g}" height="{h}" rx="{10 if left else 6}"/>')
        for i, t in enumerate(lines):
            tx, ty = (x + 14, y + 22) if left else (x + w / 2, y + h / 2 + 4.5 + 18 * (i - (len(lines) - 1) / 2))
            anchor, bold = '' if left else ' text-anchor="middle"', '' if i else ' class="h"'
            out.append(f'<text x="{tx:g}" y="{ty:g}"{anchor}{bold}>{t}</text>')
    def wire(d): out.append(f'<path class="wire" d="{d}"/>')
    box('tile', 20, 66, 720, 378, 'Compute tile, TSMC N3B', left=True)
    box('tile', 20, 468, 920, 132, 'Platform controller tile, TSMC N6', left=True)
    wire('M238 250V276M588 250V276M596 293H612M724 350H764M318 308V468')         # drawn between the boxes only
    for x in (105, 247, 389, 531): wire(f'M{x} 308V330')
    box('bg', 40, 100, 396, 152, 'P-cores, Lion Cove', left=True)
    box('bg', 452, 100, 272, 152, 'LP-E cores, Skymont, no L3', left=True)
    for i in range(4):
        box('cpu', 54 + 94 * i, 132, 86, 32, f'Core {i}'); box('mem', 54 + 94 * i, 166, 86, 28, 'L2 2.5 MB')
        box('cpu', 466 + 63 * i, 132, 55, 62, f'Core {i + 4}')
    box('mem', 54, 202, 368, 38, 'Ring and L3 cache, 8 or 12 MB')
    box('mem', 466, 202, 244, 38, 'Shared L2 cache, 4 MB')
    box('part', 40, 276, 556, 34, 'Fabric')
    for i, t in enumerate((('Xe2 graphics', '7 or 8 cores', 'L2 8 MB'), ('NPU 4', 'up to 6 tiles'), ('Media engine', 'Display engine'), ('Camera processor', 'IPU7'))):
        box('part', 40 + 142 * i, 330, 130, 96, *t)
    box('mem', 612, 276, 112, 150, 'Side cache', '8 MB', '', 'Memory', 'controller')
    box('tile', 764, 66, 176, 378, 'LPDDR5X-8533', left=True)
    box('mem', 778, 100, 148, 326, '2 packages', '16 or 32 GB', '128 bit')
    for i, t in enumerate((('PCIe', '4 lanes PCIe 4.0', '4 lanes PCIe 5.0'), ('3 Type-C ports', 'USB4', 'Thunderbolt 4'), ('USB', '2 × USB 3.2', '6 × USB 2.0'),
                           ('Radio', 'Wi-Fi 7', 'Bluetooth'), ('Other', 'Audio, security', 'I2C, SPI, eSPI'))):
        box('part', 34 + 180 * i, 504, 172, 82, *t)
    return frame(960, 620, 'Lunar Lake processor package', 'Blue: CPU cores. Green: caches and memory. The lines show logical connections.', ''.join(out), dark)

def icon():
    """SVG of gui/assets/icon.txt, one rectangle for each run of equal pixels"""
    pal, art = (Path(__file__).parent.parent / 'gui/assets/icon.txt').read_text().split('\n\n'); pal = dict(l.split() for l in pal.split('\n'))
    rects = [f'<rect x="{m.start()}" y="{y}" width="{len(m[0])}" height="1" fill="#{pal[m[1]]}"/>' for y, l in enumerate(art.split()) for m in re.finditer(r'(\w)\1*', l)]
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22" shape-rendering="crispEdges">{"".join(rects)}</svg>\n'

if __name__ == '__main__':
    for f, args in CHARTS.items():
        (Path(__file__).parent.parent / 'docs' / f'{f}.svg').write_text(svg(*args, dark='--dark' in sys.argv))
    for f, draw in (('lunarlake', diagram), ('hibernate', hibernate)):
        (Path(__file__).parent.parent / 'docs' / f'{f}.svg').write_text(draw('--dark' in sys.argv))
    (Path(__file__).parent.parent / 'etc' / 'lnl-monitor.svg').write_text(icon())
