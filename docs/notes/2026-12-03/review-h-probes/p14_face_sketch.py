import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p14-face.solid')
def say(w, label): w.idle(); t = w.ui(); print(label, st(t), flush=True); return t
with opened(p) as w:
    w.idle(); w.press('Top'); w.idle()
    mm(w, 0, 0); say(w, '1 face clicked'); w.press('Sketch on Face'); say(w, '2 Sketch on Face')
    w.frame('p14-sketch')
    print([l for l in w.ui().splitlines() if 'Dimension' in l or 'Convert' in l][:4])
