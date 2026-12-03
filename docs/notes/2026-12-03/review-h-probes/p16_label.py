import sys; sys.path.insert(0, '.')
from win import *
p = SCR / 'out/p16-label.solid'
p.write_text(json.dumps(dict(format='solid-document', version=10, units='mm', next_id=1, items=[])))
def say(w, label): w.idle(); t = w.ui(); print(label, st(t), flush=True); return t
with opened(p) as w:
    w.press('Sketch Front'); w.press('Line'); w.point(-40, 0); w.point(40, 0); w.key('Escape'); w.key('Escape')
    w.press('Dimension'); w.point(0, 0); t = say(w, 'dimension on line')
    w.key('ReturnKey'); w.key('Escape'); w.key('Escape'); say(w, 'after')
    t = w.ui(); print([l for l in t.splitlines() if '80' in l][:5])
    w.frame('p16-label')
