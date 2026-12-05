import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
P = ROOT/'docs/notes/2026-12-03/by-hand-8/parts'
path = WORK/'replace.solid'; shutil.copy(P/'plate-built.solid', path)
with opened(path, 'replace') as w:
    w.settled(); print('designer file tree', [b for b in w.buttons() if re.match(r'(Rib|Hole|Chamfer|Fillet) \d', b)])
    w.press('Union 1'); w.press('Delete'); w.press('Delete Union 1 only'); w.settled()
    w.pressp('Sketch 4'); w.press('Edit Sketch'); w.click(462, 449); print('clicked lost curve ->', w.status())
    w.press('Replace Reference'); print('Replace Reference ->', w.status())
    w.pressp('Fillet 1'); print('pressed Fillet 1 ->', w.status(), re.findall(r'text_field ="([^"]*)"', w.ui())[:1], 'Finish Sketch' in w.buttons())
    if 'Finish Sketch' in w.buttons(): w.press('Finish Sketch'); print('finish ->', w.status())
    w.press('Delete'); print('Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete ') or b == 'Cancel'])
    if 'Cancel' in w.buttons(): w.press('Cancel'); print('question cancelled')
    w.settled(); d = w.save(); print('REPLACE saved', [i['name'] for i in d['items']], flush=True)
