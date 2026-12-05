from special import *
CMDS = ['Fillet','Chamfer','Shell','Mirror','Linear Pattern','Circular Pattern','Hole','Plane','Union','Cut','Intersect','Extrude','Revolve','Measure','Move','Rotate','Edges','Suppress','Roll Back','Hide','Show']
def go():
    t='ad'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); w.key('Escape'); row(w,'Box 2'); n0=names_saved(w)
        said,q,qt=do_delete(w,'key','cancel'); print('AD Delete Box 2 ->', repr(said), state(w,t+'0'), flush=True)
        bs = w.buttons()
        for c in CMDS:
            if c not in bs: print('AD', c, 'no button', flush=True); continue
            w.press(c); w.settled(); st = w.status(); n1 = names_saved(w)
            print(f'AD {c}: {st!r} | file changed: made={[n for n in n1 if n not in n0[:0]+n1 and n not in ["Box 1","Fillet 1","Sketch 1"]]} names={n1}', flush=True)
            w.key('Escape'); w.settled()
wrap(go)
