import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p3-cal.solid')
with opened(p) as w:
    w.idle()
    w.press('Top'); w.idle()
    print('canvas', w.canvas())
    w.press('Hole'); w.expect('Click a flat face to drill there')
    for uv in [(10, 10), (-20, 5)]:
        w.point(*uv); w.expect('Created Hole'); w.idle()
    w.key('Escape')
    d = w.save()
    for i in d['items']:
        if 'hole' in i: print(i['name'], i['hole']['at']['point'])
    w.frame('p3-top')
