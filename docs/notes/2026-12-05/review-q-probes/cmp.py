from part3 import *
def idle_dbl():
    t='cmp-dbl'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); dbl(w,'Box 2'); print('CMP dbl:', four(w,t), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('   Delete ->', said, q, names_saved(w))
def twice():
    t='cmp-twice'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); w.key('Escape'); row(w,'Fillet 1'); w.rc('key','c=Delete','wait=1'); w.settled()
        print('CMP twice after one:', four(w,t), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('   second Delete ->', said, q, names_saved(w))
def linear_dbl():
    t='cmp-lindbl'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.press('Linear Pattern'); row(w,'Box 2'); dbl(w,'Box 2')
        print('CMP linear dbl:', four(w,t), 'Cancel' in w.buttons(), flush=True)
        w.key('Escape'); print('   Escape ->', w.status(), four(w,t+'2'))
        said,q,qt=do_delete(w,'key','cancel'); print('   Delete ->', said, q, names_saved(w))
for f in (idle_dbl, twice, linear_dbl): wrap(f)
