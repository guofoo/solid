from special import *
def go():
    t='so'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.press('Plane'); w.click(*w.b1, shift=True); w.settled()
        print('SO plane picked:', state(w,t+'0'), 'Cancel' in w.buttons(), flush=True)
        ms=rcview(w,*w.b2); print('SO menu:', ms, flush=True)
        if 'Select Other' in ms: w.menu('Select Other'); w.settled()
        print('SO after Select Other:', state(w,t+'1'), 'plane tool open:', 'Cancel' in w.buttons(), flush=True)
        w.key('ReturnKey'); w.settled(); print('SO Return after:', state(w,t+'2'), names_saved(w), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('SO Delete ->', repr(said), q, names_saved(w), flush=True)
wrap(go)
