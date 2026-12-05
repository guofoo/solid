import sys, json, re
sys.argv = [sys.argv[0], 'none-of-the-old-cases'] + sys.argv[1:]
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from p5_sides import *
O = sys.argv[2:]
def go(n): return not O or n in O
def s1(w):
    w.press('Box'); w.settled(); print('  added', w.status())
    w.pressp('Fillet 2'); shift_row(w, 'Box 3', 'shift'); print('  two ->', w.status())
    w.press('Plane'); print('  plane ->', w.status())
    w.press('Undo'); w.settled(); print('  undo ->', w.status())
def s2(w):
    ready_edges(w)
    fl = re.findall(r'#([a-f0-9]+) text_field ="([^"]*)" focusable,editable 1154,(\d+) ', w.ui()); print('  fields', [(v, y) for _, v, y in fl][:4])
    node, val = next((n, v) for n, v, y in fl if v == '3')
    w.rc('ui', 'type', f'node={node}', 't=4', 'from=0', f'to={len(val)}'); w.key('ReturnKey'); w.settled(); print('  radius ->', w.status())
    w.key('Escape'); print('  escape ->', w.status())
def s3(w):
    w.press('Top'); w.press('Fit'); w.key('Escape'); w.rc('grab', f'out={WORK}/p6d-top.png'); w.press('Hole'); print('  hole ->', w.status())
    x, y, ww, hh = w.canvas(); w.click(x + int(ww*0.30), y + hh//2); w.settled(); print('  click ->', w.status())
    w.press('Box 2'); print('  row ->', w.status())
def s4(w):
    ready_edges(w); w.key('Escape'); print('  esc1 ->', w.status()); w.key('Escape'); print('  esc2 ->', w.status())
def s5(w):
    x, y = row_xy(w, 'Fillet 2'); w.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1'); w.rc('mouse', 'k=click', f'x={x}', f'y={y}', 'b=2', 'wait=1')
    items = re.findall(r'menu_item "([^"]*)"', w.ui()); print('  row menu', items, w.status())
    pick = next((i for i in items if i in ('Edges', 'Edit Edges', 'Plane', 'Mirror', 'Linear Pattern')), None)
    if pick: w.menu(pick); print('  chose', pick, '->', w.status()); w.pressp('Box 2'); print('  row ->', w.status())
    else: w.key('Escape')
if go('s1'): run('s1-two-undo', s1)
if go('s2'): run('s2-field-in-edges', s2)
if go('s3'): run('s3-made-then-row', s3)
if go('s4'): run('s4-escape-twice', s4)
if go('s5'): run('s5-row-menu', s5)
