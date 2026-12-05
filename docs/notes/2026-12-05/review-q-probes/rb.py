from states import *
def rb():
    t='rb'; p=fixture(t,fx('plain'))
    with opened(p,t) as w:
        w.settled(); calibrate(w); rcrow(w,'Fillet 1'); w.menu('Roll Back'); w.settled()
        print('RB after Roll Back:', state(w,t+'0'), flush=True)
        w.press('Linear Pattern'); w.settled(); print('RB Linear Pattern pressed:', state(w,t+'1'), flush=True)
        d=w.save(); print('RB saved:', [(i['name'], {k:v for k,v in i.items() if k in ('pattern','linear_pattern','source')}) for i in d['items']][-2:], flush=True)
wrap(rb)
