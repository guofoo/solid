from special import *
def go(tool):
    t = 'f3-'+tool.replace(' ', ''); p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); w.click(*w.b2); w.settled(); s0 = state(w, t+'0')
        w.press(tool); s1 = state(w, t+'1'); vals = [v for _, v in fields(w.ui())]
        if '20' not in vals: print(f'F3 {t}: before {s0}\n   pressed: {s1}\n   no Width field: {vals[:6]}', flush=True); return
        field(w, vals.index('20'), '33'); w.settled(); s2 = state(w, t+'2')
        d = w.save(); box2 = [i for i in d['items'] if i['name'] == 'Box 2']
        print(f'F3 {t}: before {s0}\n   pressed: {s1}\n   Width 33 + Return: {s2}\n   saved Box 2 size: {box2[0].get("size") if box2 else None}', flush=True)
        said, q, qt = do_delete(w, 'key', 'cancel'); print('   Delete ->', repr(said), q, names_saved(w), flush=True)
for tool in ('Fillet', 'Chamfer', 'Mirror', 'Shell', 'Plane', 'Linear Pattern', 'Hole', 'Measure'): wrap(go, tool)
