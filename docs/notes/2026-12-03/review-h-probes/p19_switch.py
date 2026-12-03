import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p19-switch.solid')
def clean(w):
    w.key('Escape'); w.key('Escape')
    while any(f'button "{n}' in w.ui() for n in ('Linear Pattern 1', 'Circular Pattern 1', 'Mirror 1', 'Chamfer 2', 'Fillet 2', 'Shell 1')):
        w.press('Undo'); show(w, '   undo')
with opened(p) as w:
    w.idle(); w.press('Top'); w.idle()
    for second in ['Linear Pattern', 'Circular Pattern', 'Mirror', 'Shell', 'Hole']:
        w.press('Fillet'); mm(w, 50, 0); show(w, f'Fillet + edge, then {second}')
        w.press(second); show(w, f'  {second} pressed')
        clean(w)
    w.press('Shell'); mm(w, 0, 0); show(w, 'Shell + top face, then Mirror'); w.press('Mirror'); show(w, '  Mirror pressed'); clean(w)
