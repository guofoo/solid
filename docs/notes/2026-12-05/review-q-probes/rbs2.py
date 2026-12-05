from states import *
def go():
    t='rbs2'; p=fixture(t,fx('plain'))
    with opened(p,t) as w:
        w.settled(); calibrate(w); rcrow(w,'Fillet 1'); w.menu('Roll Back'); w.settled()
        rr(w,'Box 2'); w.settled(); print('RBS after Box 2:', state(w,t+'0'), flush=True)
        rr(w,'Fillet 1'); w.settled(); print('RBS after Fillet 1 (rolled back):', state(w,t+'1'), flush=True)
        w.key('Escape'); print('RBS Escape:', state(w,t+'2'), flush=True)
        rr(w,'Fillet 1'); w.settled(); print('RBS Fillet 1 again:', state(w,t+'3'), flush=True)
wrap(go)
