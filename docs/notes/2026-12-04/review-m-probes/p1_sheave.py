import sys, json, re, shutil, math
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
v = 2*math.pi*(115/3)*20
print('hand: groove', v, 'after', 61826.543-v)
for route in ['selected', 'command-first']:
    path = WORK/f'sheave-{route}.solid'; shutil.copy(ROOT/'demos/fixtures/v034-sheave.solid', path)
    with opened(path, f'sheave-{route}') as w:
        w.press('Revolve 1'); print(route, 'before', w.exact())
        if route == 'selected':
            w.press('Sketch 2'); w.press('Revolve Cut')
        else:
            x, y, ww, hh = w.canvas(); w.click(x+8, y+8)
            w.press('Revolve Cut'); print(route, w.status()); w.press('Sketch 2')
        print(route, 'asks', w.status(), re.findall(r'menu_item "([^"]*)"', w.ui()))
        w.menu('Horizontal axis')
        w.settled()
        print(route, 'made', w.status())
        w.pressp('Cut 1'); print(route, 'Cut 1 volume', w.exact())
        w.pressp('Sketch 1'); w.press('Edit Sketch')
        w.press('Diameter 4 = Ø80 mm')
        node = w.rc('ui', 'find', 'role=text_field', 'nth=2')
        m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        w.rc('ui', 'type', f'node={m[1]}', 't=100', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
        w.expect('Diameter 4 = Ø100 mm')
        w.press('Finish Sketch'); w.settled()
        print(route, 'after rim 100 status', w.status())
        w.pressp('Cut 1'); print(route, 'Cut 1 panel', w.texts('pieces', 'volume'))
        d = w.save()
# The designer's own sheave-built: what does it say about its Cut 1, made about the projected rim line?
path = WORK/'sheave-built.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid', path)
with opened(path, 'sheave-built') as w:
    w.settled(); print('built status', w.status())
    w.pressp('Cut 1'); print('built Cut 1', w.texts('volume', 'axis', 'pieces', 'about'))
    w.pressp('Hole 3'); print('built Hole 3', w.exact())
