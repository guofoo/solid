import sys; sys.path.insert(0, '.')
from win import *
KS = 5.73 / 3.69
def sm(w, x, z, **kw): w.point(KS * x, -KS * z, **kw)
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p15-dim.solid')
def say(w, label): w.idle(); t = w.ui(); print(label, st(t), flush=True); return t
def sketch(w):
    d = w.save(); s = next(i['sketch'] for i in d['items'] if 'sketch' in i)
    return [(c['type'], c.get('value'), c.get('reference')) for c in s['constraints']], len(s['curves'])
with opened(p) as w:
    w.idle(); w.press('Top'); w.idle(); mm(w, 0, 0); w.press('Sketch on Face'); w.idle(); w.key('Escape')
    w.press('Dimension'); say(w, 'D1a Dimension')
    sm(w, -50, 10); say(w, 'D1b left edge'); sm(w, 50, 10); t = say(w, 'D1c right edge')
    print('   labels', re.findall(r'static_text "([0-9.]+)"', t)[:6])
    w.key('Escape'); print('  ', sketch(w))
    w.press('Dimension'); sm(w, 0, -30); say(w, 'D2a far edge'); sm(w, 0, 30); say(w, 'D2b near edge'); w.key('Escape'); print('  ', sketch(w))
    w.press('Dimension'); sm(w, 50, 10); say(w, 'D3a right edge'); sm(w, 70, 40); say(w, 'D3b empty space'); w.key('Escape'); print('  ', sketch(w))
    w.press('Dimension'); sm(w, -50, 10); say(w, 'D4a left edge'); sm(w, 0, 30); say(w, 'D4b perpendicular edge'); w.key('Escape')
    w.press('Convert'); say(w, 'C1a Convert'); sm(w, 50, 10); say(w, 'C1b edge'); print('  ', sketch(w))
    w.press('Undo'); say(w, 'C1c Undo'); print('  ', sketch(w))
    w.press('Convert'); w.press('Offset'); say(w, 'C2 Convert then Offset'); sm(w, 50, 10); say(w, 'C2b edge clicked'); w.key('Escape'); print('  ', sketch(w))
    w.frame('p15-end')
