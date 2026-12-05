from allmenus import *
def go():
    t='rn'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); setup(w,'shell'); rcrow(w,'Fillet 1'); w.menu('Rename'); w.settled()
        print('RN after Rename:', state(w,t+'1'), flush=True)
wrap(go)
