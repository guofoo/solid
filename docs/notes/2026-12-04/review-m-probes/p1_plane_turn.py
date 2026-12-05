import sys, json, re
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *

if 0:
 # Case 1: Plane, Shift-click the first of two faces, Escape / Cancel Plane, Delete.
  for how in ['escape', 'cancel']:
    path = WORK/f'plane-{how}.solid'
    write_doc(path, [box(1, 'Box 1')])
    with opened(path, f'plane-{how}') as w:
        w.press('Top'); w.key('Escape')
        w.press('Plane')
        x, y = w.centre(); w.click(x, y, shift=True)
        print(how, 'after shift', w.texts('face', 'plane', 'pick'))
        if how == 'escape': w.key('Escape')
        else:
            b = [v for v in w.buttons() if 'Cancel' in v]; print('cancel buttons', b); w.press(b[0])
        print(how, 'after leave', w.texts('plane', 'select'))
        w.press('Delete')
        print(how, 'after delete', w.texts('delete', 'nothing'))
        d = w.save(); print('CASE1', how, 'saved items', [i['name'] for i in d['items']], flush=True)

# Case 2: Revolve, then Revolve Cut; click an unused sketch; leave the axis list by Escape, another command, Undo; Delete.
def turn_doc(path):
    # Box 1 and a loose closed sketch on the Front plane beside it (a rectangle away from the box).
    pts = [dict(id=1, at=[30.0, 2.0]), dict(id=2, at=[40.0, 2.0]), dict(id=3, at=[40.0, 8.0]), dict(id=4, at=[30.0, 8.0])]
    curves = [dict(id=k+1, number=k+1, type='line', a=k+1, b=(k+1) % 4+1) for k in range(4)]
    sk = item(2, 'Sketch 1', sketch=dict(plane='xy', next_ids=[5, 5, 1], points=pts, curves=curves, constraints=[], outlines=[dict(id=1, curves=[1, 2, 3, 4])]))
    write_doc(path, [box(1, 'Box 1'), sk], version=41)

for cmd in ['Revolve', 'Revolve Cut'][:]:
    for how in ['escape', 'other', 'undo']:
        tag = f"turn-{cmd.replace(' ', '')}-{how}"
        path = WORK/(tag+'.solid'); turn_doc(path)
        try:
            with opened(path, tag) as w:
                orig = path.read_bytes()
                w.key('Escape')
                w.press(cmd)
                print(tag, 'pressed', w.texts('pick', 'sketch', 'axis'))
                w.press('Sketch 1')
                t = w.ui()
                print(tag, 'after sketch', w.texts('axis', 'centreline', 'part', 'cut'), re.findall(r'menu_item "([^"]*)"', t))
                if how == 'escape': w.key('Escape')
                elif how == 'other': w.press('Extrude')
                else: w.press('Undo')
                print(tag, 'after leave', w.texts('cancel', 'pick', 'select', 'undo', 'nothing'))
                if how == 'other': w.key('Escape')
                w.press('Delete')
                print(tag, 'after delete', w.texts('delet', 'nothing'))
                d = w.save(); print('CASE2', tag, 'saved', [i['name'] for i in d['items']], flush=True)
        except Exception as e:
            print('CASE2', tag, 'ERROR', repr(e)[:400], flush=True)
