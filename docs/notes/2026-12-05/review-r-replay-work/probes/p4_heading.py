import sys, json, re
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewN/probes')
from mw import *
# M1 with a part's heading: Edges open on Fillet 1 of Part 1, press the heading of Part 2, then Shift+Delete.
for case in ['edges', 'control']:
    path = WORK/f'heading-{case}.solid'
    write_doc(path, [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])), box(3, 'Box 2', at=(80., 10., 0.))])
    with opened(path, f'heading-{case}') as w:
        w.press('Iso'); w.pressp('Fillet 1'); w.exact()
        if case == 'edges':
            w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
        print(case, 'headings', [b for b in w.buttons() if b.startswith('Part')])
        w.press('Part 2'); print(case, 'pressed Part 2 ->', w.status(), re.findall(r'text_field ="([^"]*)"', w.ui())[:1])
        print(case, 'key', w.rc('key', 'c=Delete', 'shift=1', 'wait=1').strip()[:80])
        print(case, 'Shift+Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete ') or b == 'Cancel'])
        if 'Cancel' in w.buttons(): w.press('Cancel'); print(case, 'question cancelled')
        w.settled(); d = w.save(); print('HEADING', case, [i['name'] for i in d['items']], flush=True)
