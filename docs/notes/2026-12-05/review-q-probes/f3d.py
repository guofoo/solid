from special import *
def go(src):
    t='f3d-'+src; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w)
        if src=='row': row(w,'Box 2')
        else: w.click(*w.b2)
        w.press('Plane'); w.settled()
        print('F3D', src, 'Plane pressed:', state(w,t+'1'), 'Cancel Plane' in w.buttons(), [m for m in re.findall(r'static_text "([^"]*)" 1083,', w.ui()) if m.startswith(('Picked','Selected'))], flush=True)
        vals=[v for _,v in fields(w.ui())]
        if '20' not in vals: print('   no field', vals[:6]); return
        field(w, vals.index('20'), '33'); w.settled()
        print('   Width 33 + Return:', state(w,t+'2'), 'Cancel Plane' in w.buttons(), flush=True)
        w.click(*w.b1); w.settled(); print('   then a face clicked:', state(w,t+'3'), names_saved(w), flush=True)
for s in ('row','face'): wrap(go,s)
