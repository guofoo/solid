from lib import *
FX = [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])),
      box(3, 'Box 2', 20, 20, 20, (45., 10., 0.)), rect_sketch(4, 'Sketch 1')]
p = fixture('explore', FX)
with opened(p, 'explore') as w:
    w.settled(); show(w, 'Fillet 1'); w.key('Escape'); w.press('Top'); w.press('Fit')
    print('BUTTONS', w.buttons())
    print('ROWMENU Fillet 1', rcrow(w, 'Fillet 1')); w.key('Escape')
    print('ROWMENU Sketch 1', rcrow(w, 'Sketch 1')); w.key('Escape')
    print('HEADMENU', [b for b in w.buttons() if 'Part' in b])
    x, y = w.centre()
    for dx in (-120, -80, -40, 0, 40, 80, 120, 160):
        w.click(x+dx, y); print('CLICK', dx, w.status())
    w.key('Escape')
    print('FACEMENU', rcview(w, x-80, y)); w.key('Escape')
    print(w.texts()[:60])
