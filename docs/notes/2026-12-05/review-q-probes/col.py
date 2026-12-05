from part3 import *
p = fixture('col', FX())
with opened(p, 'col') as w:
    w.settled(); show(w, 'Fillet 1'); calibrate(w)
    t_plane(w); print('PLANE', w.status(), colours(w, 'col1'))
    w.key('Escape'); row(w, 'Box 2'); print('SEL', colours(w, 'col2'))
    w.press('Linear Pattern'); print('LIN', w.status(), colours(w, 'col3'))
    w.key('Escape'); w.click(*w.b1); print('FACE', w.status(), four(w,'col4'))
