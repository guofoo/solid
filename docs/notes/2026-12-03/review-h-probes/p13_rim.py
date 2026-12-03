import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/boss-hole.solid', 'p13-rim.solid')
with opened(p) as w:
    w.idle(); w.press('Top'); w.idle()
    w.press('Linear Pattern'); w.press('Hole 1'); show(w, '1 LP + Hole 1')
    mm(w, 28, 0); show(w, '2 rim clicked')
    w.key('ReturnKey'); show(w, '3 Return'); w.idle(); t = show(w, '4 settled')
    w.key('Escape')
    d = w.save(); print([(i['name'], i.get('pattern')) for i in d['items'] if 'pattern' in i])
    # select-first: Hole 1 then shift-click the rim, then Linear Pattern
    w.press('Undo'); show(w, '5 Undo')
    w.press('Hole 1'); mm(w, 28, 0, extra=('shift=1',)); show(w, '6 Hole 1 + rim'); w.press('Linear Pattern'); w.idle(); show(w, '7 Linear Pattern pressed')
