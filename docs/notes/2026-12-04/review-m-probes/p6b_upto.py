import sys, json, re, shutil, os
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
import mw
if os.environ.get('APP_ROOT'):
    from pathlib import Path
    mw.APP = Path(os.environ['APP_ROOT'])/'target/release/solid'; mw.REMOTE = Path(os.environ['APP_ROOT'])/'target/release/solid-remote'
from four import *
def it(i, name, position=(0, 0, 0), **kind):
    return dict(id=i, name=name, position=list(position), rotation=[0, 0, 0], color=[138, 160, 186], visible=True, **kind)
def bx(i, name, size, position=(0, 0, 0)): return it(i, name, position, shape=dict(type='box', width=size[0], height=size[1], depth=size[2]))
def circle(i, name, center, radius, z=0):
    return it(i, name, (0, 0, z), sketch=dict(plane='xy', points=[dict(id=1, at=center)], curves=[dict(id=1, type='circle', center=1, radius=radius)], constraints=[], outlines=[dict(id=i, curves=[1])]))
def row_xy(w, name):
    m = re.search(r'button "' + re.escape(name) + r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', w.ui())
    x, y, ww, hh = map(int, m.groups()); return x + ww//2, y + hh//2
def props(w): return re.findall(r'text_field ="([^"]*)" focusable,editable 1154,(\d+) ', w.ui())[:4]
TAG = os.environ.get('TAG', 'branch')
def setup(w):
    w.settled(); w.press('Boss profile'); x, y = row_xy(w, 'Stock'); w.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1'); w.rc('mouse', 'k=click', f'x={x}', f'y={y}', 'shift=1', 'wait=1')
    w.press('Extrude'); w.settled(); w.pressp('Union 1'); print('  union ->', w.status(), props(w))
    w.press('Select'); w.press('Front'); w.press('Fit')
def click_wall(w):
    x, y, ww, hh = w.canvas(); w.rc('grab', f'out={WORK}/p6b-{TAG}-frame.png')
    # Wall at x 70: find it by the frame: the right-hand box
    w.click(int(x + ww*0.80), int(y + hh*0.5)); print('  click ->', w.status())
for case in sys.argv[1:] or ['delete', 'shift', 'upto', 'stockface']:
    path = WORK/f'p6b-{TAG}-{case}.solid'
    path.write_text(json.dumps(dict(format='solid-document', version=13, units='mm', next_id=4, items=[bx(1, 'Stock', (50, 40, 30)), circle(2, 'Boss profile', [0, 0], 4, z=15), bx(3, 'Wall', (20, 20, 20), (70, 0, 0))])))
    with opened(path, f'p6b-{TAG}-{case}') as w:
        setup(w)
        before = [i['name'] for i in w.save()['items']]
        if case.startswith('stockface'):
            x, y, ww, hh = w.canvas(); w.click(int(x + ww*0.25), int(y + hh*0.576)); print('  click stock ->', w.status())
            if case == 'stockface-edit':
                fl = re.findall(r'#([a-f0-9]+) text_field ="([^"]*)" focusable,editable 1154,(\d+) ', w.ui()); print('  fields', [(v, y) for _, v, y in fl][:5])
                node, val, _ = next((n, v, y) for n, v, y in fl if re.fullmatch(r'-?\d+(\.\d+)?', v))
                w.rc('ui', 'type', f'node={node}', 't=12', 'from=0', f'to={len(val)}'); w.key('ReturnKey'); w.settled(); print('  edited', val, '-> 12:', w.status())
                d = w.save(); print('  saved', [(i['name'], i.get('extrude'), i.get('shape')) for i in d['items'] if i['name'] in ('Extrude 1', 'Stock')])
            if case == 'stockface-upto':
                w.rc('ui', 'act', 'q=role=button name="Choose end"', 'press', 'wait=1'); print('  ends', re.findall(r'menu_item "([^"]*)"', w.ui()))
                w.menu('Up to Face'); w.settled(); print('  up to face ->', w.status())
        else:
            click_wall(w)
        if case == 'upto':
            fl = re.findall(r'text_field ="([^"]*)" focusable,editable 1154,(\d+) ', w.ui()); print('  fields', fl[:6])
        f = four(w, f'p6b-{TAG}-{case}'); pa = props(w)
        if case.endswith('shift'): w.rc('key', 'c=Delete', 'shift=1', 'wait=1')
        else: w.press('Delete')
        said = w.status(); q = [b for b in w.buttons() if re.match(r'Delete (\d+|.* only)$', b)]
        if 'Cancel' in w.buttons() and q:
            qt = [t for t in w.texts('?') if '?' in t][:1]; w.press('Cancel'); said = f'QUESTION {qt} {q} (cancelled)'
        w.settled(); after = [i['name'] for i in w.save()['items']]
        print(f'UPTO {TAG} {case}: status={f["status"]!r} lit={f["lit"]} props={pa} | Delete -> {said!r} | gone={[n for n in before if n not in after]}', flush=True)
