import sys; sys.path.insert(0, '.')
from win import *
p = SCR / 'out/p10-wheel.solid'
p.write_text(json.dumps(dict(format='solid-document', version=10, units='mm', next_id=1, items=[])))
def at(w, u, v):
    x, y, ww, h = w.canvas(); s = min(ww, h) / 200
    return round(x + ww/2 + u*s), round(y + h/2 - v*s)
def scroll(w, u, v, dy, n=1):
    X, Y = at(w, u, v)
    w.rc('mouse', 'k=move', f'x={X}', f'y={Y}', 'wait=1')
    for _ in range(n): w.rc('mouse', 'k=scroll', f'x={X}', f'y={Y}', 'dx=0', f'dy={dy}', 'wait=1')
def say(w, label): w.idle(); t = w.ui(); print(label, st(t), flush=True); return t
with opened(p) as w:
    w.press('Sketch Front'); w.press('Line'); w.point(70, 60); w.point(90, 60); w.key('Escape'); w.key('Escape')
    say(w, 'line drawn')
    w.point(80, 60); say(w, 'click on line before zoom')
    w.key('Escape')
    for dy, n, label in [(120, 3, 'in 3'), (-120, 6, 'out 6'), (120, 20, 'in 20 (large)'), (-120, 40, 'out 40 (small)')]:
        scroll(w, 80, 60, dy, n); w.point(80, 60); t = say(w, f'after zoom {label}, click at same spot'); w.key('Escape')
        w.frame('p10-' + label.replace(' ', '_').replace('(', '').replace(')', ''))
    # zoom while the Line tool is active, then click there: does the line start at the line's midpoint?
    w.press('Line'); scroll(w, 80, 60, 120, 10); say(w, 'Line tool, zoomed in 10')
    w.point(80, 60); w.point(80, 40); w.key('Escape'); w.key('Escape')
    d = w.save(); s = next(i['sketch'] for i in d['items'] if 'sketch' in i)
    print('points', s['points'])
