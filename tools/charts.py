#!/usr/bin/env python3
"""Draws docs/battery.svg and docs/soc.svg from the runs in docs/findings.md.  charts.py [--dark]   (--dark: only the dark colors)"""
import sys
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
LIGHT = dict(bg='#ffffff', ink='#1f2328', muted='#59636e', grid='#d8dee4', b0='#b6bec8', b1='#2a78d6', d0='#59636e', d1='#0b3f7d')
DARK = dict(bg='#0d1117', ink='#f0f6fc', muted='#9198a1', grid='#2b3138', b0='#59626d', b1='#2f7fdd', d0='#c4ccd5', d1='#cfe4ff')
X0, X1, W = 170, 610, 760

def css(c):
    return (f".bg{{fill:{c['bg']}}}.h,.v{{stroke:{c['bg']}}}text{{fill:{c['ink']}}}.m{{fill:{c['muted']}}}.g{{stroke:{c['grid']}}}" +
            ''.join(f".b{i}{{fill:{c[f'b{i}']}}}.d{i}{{fill:{c[f'd{i}']};stroke:{c['bg']}}}" for i in (0, 1)))

def mean(v): return sum(v) / len(v) + 1e-9      # 1.175 becomes 1.18, as in the tables

def svg(title, top, step, groups, dark=False):
    x = lambda w: X0 + (X1 - X0) * w / top
    y, body = 78, []
    for name, rows in groups.items():
        body.append(f'<text x="20" y="{y}" class="h">{name}</text>'); y += 12
        for i, (label, runs) in enumerate(rows):
            m = mean(runs); note = f'{m:.2f} W' + (f' ({100 * (m / mean(rows[0][1]) - 1):.0f} %)'.replace('-', '−') if i else '')
            body.append(f'<text x="{X0 - 12}" y="{y + 15}" text-anchor="end">{label}</text>'
                        f'<path class="b{i}" d="M{X0} {y + 3}H{x(m) - 4:.1f}q4 0 4 4v6q0 4 -4 4H{X0}z"/>' +
                        ''.join(f'<circle class="d{i}" cx="{x(r):.1f}" cy="{y + 10}" r="4.5"/>' for r in sorted(runs)) +
                        f'<text x="{x(max(runs)) + 14:.1f}" y="{y + 15}" class="v">{note}</text>'); y += 26
        y += 26
    bottom = y - 30
    ticks = ''.join(f'<path class="g" d="M{x(t):.1f} 84V{bottom}"/><text class="m" x="{x(t):.1f}" y="{bottom + 18}" text-anchor="middle">{t:g} W</text>'
                    for t in (step * i for i in range(round(top / step) + 1)))
    style = css(DARK) if dark else css(LIGHT) + '@media(prefers-color-scheme:dark){' + css(DARK) + '}'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {bottom + 32}" role="img" aria-label="{title}">'
            f'<style>text{{font:13px system-ui,"Segoe UI",Helvetica,Arial,sans-serif}}.t{{font-size:17px;font-weight:600}}.h,.v{{font-weight:600}}.d0,.d1{{stroke-width:1.5}}.h,.v{{paint-order:stroke;stroke-width:5;stroke-linejoin:round}}{style}</style>'
            f'<rect class="bg" width="{W}" height="{bottom + 32}" rx="8"/><text x="20" y="30" class="t">{title}</text>'
            f'<text x="20" y="50" class="m">Bar: mean. Dot: one run. Lower is better.</text>{ticks}{"".join(body)}</svg>\n')

if __name__ == '__main__':
    for f, args in CHARTS.items():
        (Path(__file__).parent.parent / 'docs' / f'{f}.svg').write_text(svg(*args, dark='--dark' in sys.argv))
