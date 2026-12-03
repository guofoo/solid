import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p5-refs.solid')
def undo_new(w):
    while any(f'button "{n}' in w.ui() for n in ('Linear Pattern 1', 'Circular Pattern 1', 'Mirror 1')):
        w.press('Undo'); show(w, '   undo')
with opened(p) as w:
    w.idle(); w.press('Top'); w.idle()
    w.press('Linear Pattern'); w.press('Hole 1'); w.key('ReturnKey'); show(w, '1 LP cmd-first Hole 1, Return')
    w.key('Escape'); undo_new(w)
    w.press('Mirror'); w.press('Hole 1'); mm(w, 0, 0); show(w, '2a Mirror cmd-first Hole 1 + top face'); w.key('ReturnKey'); show(w, '2b Return')
    w.key('Escape'); undo_new(w)
    w.press('Circular Pattern'); w.press('Hole 1'); mm(w, 50, 0); show(w, '3a Circular cmd-first Hole 1 + edge'); w.key('ReturnKey'); show(w, '3b Return')
    w.key('Escape'); undo_new(w)
    w.key('Escape')
    w.press('Hole 1'); w.expect('text_field ="Hole 1"'); mm(w, 50, 0, extra=('shift=1',)); show(w, '4a select-first Hole 1 + shift edge')
    w.press('Linear Pattern'); show(w, '4b Linear Pattern pressed')
    w.key('Escape'); undo_new(w)
    # control: the same on a part with nothing after the Hole (Hole 1 is the last feature)
p2 = SCR / 'out/p5-control.solid'
d = json.loads(p.read_text()); d['items'] = [i for i in d['items'] if i['name'] in ('Box 1', 'Hole 1')]
p2.write_text(json.dumps(d))
with opened(p2) as w:
    w.idle(); w.press('Top'); w.idle()
    w.press('Linear Pattern'); w.press('Hole 1'); mm(w, 50, 0); show(w, 'C1 control LP cmd-first Hole 1 + edge'); w.key('ReturnKey'); show(w, 'C2 Return')
