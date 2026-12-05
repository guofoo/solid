from special import *
def go():
    t='sk'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); w.key('Escape'); row(w,'Sketch 1'); said,q,qt=do_delete(w,'shift','cancel'); print('SK Shift+Delete on Sketch 1 ->', repr(said), q, flush=True)
wrap(go)
