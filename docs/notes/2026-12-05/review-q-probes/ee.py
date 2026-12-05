from allmenus import *
def go(pre):
    t='ee-'+pre; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w)
        if pre=='shell': setup(w,'shell')
        rcrow(w,'Fillet 1'); w.menu('Edit Edges'); w.settled(); print('EE', pre, state(w,t), flush=True)
        w.key('Escape'); w.settled(); print('   Escape:', state(w,t+'e'), flush=True)
        w.key('ReturnKey'); w.settled(); print('   Return:', state(w,t+'r'), names_saved(w), flush=True)
for pre in ('idle','shell'): wrap(go,pre)
