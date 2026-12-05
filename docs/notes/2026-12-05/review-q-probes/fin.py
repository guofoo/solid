from special import *
def dq_colours():
    t='fin-dq'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); w.key('Escape'); row(w,'Box 1'); w.rc('key','c=Delete','wait=1')
        print('FIN dq colours:', {k:v for k,v in colours(w,t).items()}, flush=True); w.press('Cancel')
        row(w,'Part 1'); w.rc('key','c=Delete','wait=1'); print('FIN dq heading colours:', {k:v[0] for k,v in colours(w,t+'h').items()}, flush=True); w.press('Cancel')
def both():
    t='fin-both'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); row(w,'Box 2'); w.press('Mirror')
        c=colours(w,t); print('FIN both (Box 2 selected and picked by Mirror):', c, w.status(), flush=True)
        w.rc('grab',f'out={WORK}/fin-both-full.png')
        w.press('Linear Pattern'); row(w,'Box 1'); print('FIN picked only (Linear, Box 1 picked, nothing selected):', colours(w,t+'2'), flush=True)
def hole_next():
    t='fin-hole'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.press('Hole'); w.click(*w.b1); w.settled()
        print('FIN hole first:', state(w,t+'1'), [b for b in w.buttons() if b in ('Apply','Cancel')], flush=True)
        w.click(w.b1[0]-30, w.b1[1]+20); w.settled(); print('FIN hole second click same body:', state(w,t+'2'), flush=True)
        print('FIN hole saved:', names_saved(w), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('FIN hole Delete ->', said, q, names_saved(w), flush=True)
def fillet_props():
    t='fin-fprops'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.click(*w.b2); w.press('Fillet')
        print('FIN fillet over a face:', state(w,t+'1'), [v for _,v in fields(w.ui())][:6], flush=True)
        i=[v for _,v in fields(w.ui())].index('20'); field(w,i,'33'); w.settled()
        print('FIN after Width 33 + Return:', state(w,t+'2'), 'Apply' in w.buttons(), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('FIN Delete ->', said, q, names_saved(w), flush=True)
for f in (dq_colours, both, hole_next, fillet_props): wrap(f)
