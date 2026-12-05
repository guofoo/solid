from upto import *
def plain_undo():
    t='undo-plain'; p=fixture(t,UFX())
    with opened(p,t) as w:
        w.settled(); w.key('Escape'); row(w,'Sketch 1'); rr(w,'Stock',shift=True); w.press('Extrude')
        w.until('Union 1', lambda: 'Union 1' in ' '.join(w.buttons())); w.key('Escape')
        w.press('Undo'); w.settled(); print('UNDO plain after Undo:', state(w,t+'1'), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('UNDO plain Delete ->', repr(said), q, names_saved(w), flush=True)
wrap(plain_undo); wrap(case,'undo')
