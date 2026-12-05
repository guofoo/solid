from special import *
def go():
    t='so3'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.press('Plane'); w.click(*w.b1, shift=True); w.settled()
        ms=rcview(w,*w.b2); w.menu('Select Other'); w.settled(); ms=menus(w); print('SO3 list:', ms, flush=True)
        if ms: w.menu(ms[0]); w.settled()
        print('SO3 after choosing', ms[:1], ':', state(w,t+'1'), flush=True)
        w.key('ReturnKey'); w.settled(); print('SO3 Return:', state(w,t+'2'), names_saved(w), flush=True)
wrap(go)
