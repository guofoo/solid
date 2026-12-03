import sys; sys.path.insert(0, '.')
import win
from win import *
which = sys.argv[1]; src = Path(sys.argv[2])
if which == 'old':
    win.APP = SCR / 'old/target/release/solid'; win.REMOTE = SCR / 'old/target/release/solid-remote'
out = {}
p = copy(src, f'p18-{which}-{src.name}')
def sweep(w, tag):
    x0, y0, cw, ch = w.canvas()
    for i in range(1, 6):
        for j in range(1, 6):
            X, Y = x0 + cw * i // 6, y0 + ch * j // 6
            w.rc('mouse', 'k=move', f'x={X}', f'y={Y}', 'wait=1'); w.rc('mouse', 'k=click', f'x={X}', f'y={Y}', 'wait=1')
            t = w.ui(); s = st(t)
            offered = [b for b in ('Sketch on Face', 'Fillet', 'Hole', 'Mirror', 'Linear Pattern') if f'button "{b}"' in t]
            out[f'{tag}|{i},{j}'] = (s[0] if s else '', offered)
            w.key('Escape')
with opened(p, f'p18-{which}') as w:
    w.idle(); w.press('Iso'); w.idle()
    sweep(w, 'iso')
    w.press('Section'); w.idle(); sweep(w, 'section'); w.press('Section'); w.idle()
    t = w.ui(); boxes = re.findall(r'#([a-f0-9]+) check_box on focusable 6,', t)
    if len(boxes) > 1:
        w.rc('ui', 'act', f'q=#{boxes[0]}', 'toggle', 'wait=1'); w.idle(); sweep(w, 'first-hidden')
json.dump(out, open(SCR / f'out/p18-{which}-{src.stem}.json', 'w'), indent=0)
print('done', which, len(out))
