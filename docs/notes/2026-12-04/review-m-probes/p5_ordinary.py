import sys
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from p5_sides import *
def top_face(w, which='box1'):
    w.press('Top'); x, y, ww, hh = w.canvas()
    # Box 1 at the origin (40 wide), Box 2 at x 80: the Top view fits both; aim by the frame
    cx = x + ww//2; px = cx - ww//6 if which == 'box1' else cx + 3*ww//10
    w.click(px, y+hh//2); print('  click', which, '->', w.status())
def shift_face(w):
    x, y, ww, hh = w.canvas(); px = x + ww//2 + 3*ww//10
    w.rc('mouse', 'k=move', f'x={px}', f'y={y+hh//2}', 'wait=1'); w.rc('mouse', 'k=click', f'x={px}', f'y={y+hh//2}', 'shift=1', 'wait=1'); print('  shift-click ->', w.status())
O = sys.argv[1:]
def go(n): return not O or n in O
if go('o1-face'): run('o1-face', lambda w: top_face(w))
if go('o2-face-shift'): run('o2-face-shift', lambda w: (top_face(w), shift_face(w)))
if go('o3-face-fillet'): run('o3-face-fillet', lambda w: (top_face(w), w.press('Fillet'), print('  fillet ->', w.status()), w.settled()))
if go('o4-heading'): run('o4-heading', lambda w: w.press('Part 1'))
if go('o5-undo'): run('o5-undo', lambda w: (w.pressp('Fillet 2'), (lambda i: (lambda n: (w.rc('ui','type',f'node={n}','t=4','from=0','to=1'), w.key('ReturnKey')))(re.search(r'#([a-f0-9]+) text_field ="3"', w.ui())[1]))(0), w.settled(), w.press('Undo'), w.settled(), print('  undo ->', w.status())))
if go('o6-duplicate'): run('o6-duplicate', lambda w: (w.press('Box 2'), w.press('Duplicate'), w.settled(), print('  dup ->', w.status())))
if go('o7-addbox'): run('o7-addbox', lambda w: (w.press('Box'), w.settled(), print('  add ->', w.status())))
if go('o8-face-plane'): run('o8-face-plane', lambda w: (top_face(w), w.press('Plane'), w.settled(), print('  plane ->', w.status())))
if go('o9-sketch-edit'): run('o9-sketch-edit', lambda w: (w.press('Sketch 1'), w.press('Edit Sketch'), w.press('Finish Sketch'), w.settled()))
if go('o10-face-escape'): run('o10-face-escape', lambda w: (top_face(w), w.key('Escape')))
if go('o11-face-shift-heading'): run('o11-face-shift-heading', lambda w: top_face(w), delete='Shift')
if go('o12-face-hole-escape'): run('o12-face-hole-escape', lambda w: (top_face(w), w.press('Hole'), print('  hole ->', w.status()), w.key('Escape')))
