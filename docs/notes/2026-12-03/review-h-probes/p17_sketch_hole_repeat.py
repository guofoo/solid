import sys; sys.path.insert(0, '.')
from win import *
for tool in ['Linear Pattern', 'Mirror']:
    p = copy(SCR / 'fx/sketch-hole-fillet.solid', f'p17-{tool.replace(" ", "")}.solid')
    with opened(p) as w:
        w.idle(); t = w.ui(); print('rows', rows(t))
        hole = next(r for r in rows(t) if r.startswith('Hole 1'))
        w.press(hole); w.idle(); w.press(tool)
        if tool == 'Mirror': w.press('Right plane')
        w.expect(f'button "{tool.replace("Pattern", "Pattern")} 1'); show(w, tool)
        w.press('Fillet 1'); w.expect('text_field ="Fillet 1"'); show(w, '  Fillet 1')
        d = w.save(); print([(i['name'], i.get('pattern') or i.get('mirror')) for i in d['items'] if 'pattern' in i or 'mirror' in i])
