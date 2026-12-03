import sys; sys.path.insert(0, '.')
from win import *
for src in ('fx/hole-fillet-chamfer.solid', 'out/p5-control.solid'):
    p = copy(SCR / src, 'p6-' + Path(src).name)
    with opened(p) as w:
        w.idle(); w.press('Top'); w.idle()
        w.press('Mirror'); show(w, f'{src} 1 Mirror pressed')
        w.press('Hole 1'); t = show(w, '2 Hole 1 picked'); print('   choose list:', 'Choose mirror plane' in t)
        mm(w, 0, 0); show(w, '3 top face clicked')
        w.key('ReturnKey'); show(w, '4 Return')
        mm(w, 0, 0); show(w, '5 top face clicked again')
        w.key('ReturnKey'); show(w, '6 Return')
