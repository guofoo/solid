import sys, json, re
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
# M1 one step on: with Edges open on Fillet 1 of Part 1, press the row Box 2 (another part), then Shell / Delete.
path = WORK/'rowcmd.solid'
write_doc(path, [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])), box(3, 'Box 2', at=(80., 10., 0.))])
with opened(path, 'rowcmd') as w:
    w.press('Iso'); w.pressp('Fillet 1'); w.exact()
    w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
    w.pressp('Box 2'); print('pressed Box 2 ->', w.status(), re.findall(r'text_field ="([^"]*)"', w.ui())[:1])
    w.press('Delete'); print('Delete ->', w.status())
    w.settled(); d = w.save(); print('ROWCMD saved', [i['name'] for i in d['items']], flush=True)
