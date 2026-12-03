import sys; sys.path.insert(0, '.')
from win import *
import png
p = SCR / 'out/p11-wheel.solid'
p.write_text(json.dumps(dict(format='solid-document', version=10, units='mm', next_id=1, items=[])))
def at(w, u, v):
    x, y, ww, h = w.canvas(); s = min(ww, h) / 200
    return round(x + ww/2 + u*s), round(y + h/2 - v*s)
def line_row(path, col):
    img = png.read(path)
    ys = [y for y in range(125, 855) if (lambda c: c[2] > 180 and c[0] < 120 and c[1] < 140)(png.px(img, col, y))]
    return ys
with opened(p) as w:
    w.press('Sketch Front'); w.press('Line'); w.point(60, 60); w.point(100, 60); w.key('Escape'); w.key('Escape'); w.idle()
    X, Y = at(w, 80, 60); print('pointer', X, Y)
    w.rc('mouse', 'k=move', f'x={X}', f'y={Y}', 'wait=1')
    total = 0
    for step in [5, 5, 5, 5, 5, 5, 5, 5]:
        for _ in range(step): w.rc('mouse', 'k=scroll', f'x={X}', f'y={Y}', 'dx=0', 'dy=-120', 'wait=1')
        total += step; f = w.frame(f'p11-in{total}'); print('in', total, 'line rows at pointer column:', line_row(f, X), flush=True)
