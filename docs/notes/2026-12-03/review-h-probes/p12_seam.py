import sys, os; sys.path.insert(0, '.')
import win
from win import *
which = sys.argv[1]; files = sys.argv[2:]
if which == 'old':
    win.APP = SCR / 'old/target/release/solid'; win.REMOTE = SCR / 'old/target/release/solid-remote'
out = {}
for f in files:
    src = Path(f); p = copy(src, f'p12-{which}-{src.name}')
    with opened(p, f'p12-{which}-{src.stem}') as w:
        w.idle()
        x0, y0, cw, ch = w.canvas()
        for view in ['Iso', 'Top', 'Front']:
            w.press(view); w.idle()
            for i in range(1, 6):
                for j in range(1, 6):
                    X, Y = x0 + cw * i // 6, y0 + ch * j // 6
                    w.rc('mouse', 'k=move', f'x={X}', f'y={Y}', 'wait=1'); w.rc('mouse', 'k=click', f'x={X}', f'y={Y}', 'wait=1')
                    t = w.ui(); s = st(t)
                    sel = re.findall(r'text_field ="([^"]*)" focusable,editable 1154,174', t)
                    out[f'{src.name}|{view}|{i},{j}'] = (s[0] if s else '', sel[0] if sel else '')
                    w.key('Escape')
json.dump(out, open(SCR / f'out/p12-{which}.json', 'w'), indent=0)
print('done', which, len(out))
