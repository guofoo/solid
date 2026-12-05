from special import *
def go():
    t='so4'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.press('Fillet'); w.click(*w.b1); w.settled()
        ms=rcview(w,*w.b2); w.menu('Select Other'); w.settled(); ms=menus(w); print('SO4 list:', ms, flush=True)
        if ms: w.menu(ms[0]); w.settled()
        print('SO4 after choosing', ms[:1], ':', state(w,t+'1'), flush=True)
        w.key('ReturnKey'); w.settled(); print('SO4 Return:', state(w,t+'2'), names_saved(w), flush=True)
wrap(go)
