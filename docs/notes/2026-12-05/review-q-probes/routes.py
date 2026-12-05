from upto import *
def survivor():
    t='rt-survivor'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); w.key('Escape'); row(w,'Fillet 1')
        said,q,qt=do_delete(w,'key','cancel'); print('RT delete Fillet 1 ->', repr(said), '|', state(w,t+'1'), names_saved(w), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('RT second Delete ->', repr(said), q, names_saved(w), flush=True)
        w.press('Fillet'); print('RT Fillet pressed after:', w.status(), flush=True); w.key('Escape')
        w.press('Linear Pattern'); print('RT Linear Pattern pressed after:', w.status(), names_saved(w), flush=True)
def undo_redo():
    t='rt-undo'; p=fixture(t,UFX())
    with opened(p,t) as w:
        w.settled(); w.key('Escape'); row(w,'Sketch 1'); rr(w,'Stock',shift=True); w.press('Extrude')
        w.until('Union 1', lambda: 'Union 1' in ' '.join(w.buttons())); w.key('Escape')
        w.press('Undo'); w.settled(); print('RT after Undo:', state(w,t+'1'), flush=True)
        w.press('Redo'); w.settled(); print('RT after Redo:', state(w,t+'2'), flush=True)
        w.press('Undo'); w.settled(); said,q,qt=do_delete(w,'key','cancel'); print('RT Undo then Delete ->', repr(said), q, names_saved(w), flush=True)
        w.press('Undo'); w.settled(); print('RT Undo of the Delete:', state(w,t+'3'), names_saved(w), flush=True)
        w.press('Redo'); w.settled(); print('RT Redo of the Delete:', state(w,t+'4'), names_saved(w), flush=True)
def double():
    t='rt-dbl'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); w.key('Escape'); dbl(w,'Box 2'); w.settled(); print('RT double click Box 2:', state(w,t+'1'), flush=True)
        said,q,qt=do_delete(w,'key','cancel'); print('RT Delete ->', repr(said), q, names_saved(w), flush=True)
        row(w,'Sketch 1'); said,q,qt=do_delete(w,'shift','cancel'); print('RT Shift+Delete Sketch 1 ->', repr(said), flush=True)
for f in (survivor, undo_redo, double): wrap(f)
