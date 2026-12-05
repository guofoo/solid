import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewN/probes')
from mw import *
# Finding probe: with Edges open on Fillet 2, press the Fillet 1 row in the tree, then Delete.
# Control: the same without Edges open.
def doc(path):
    write_doc(path, [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])),
                     item(3, 'Fillet 2', fillet=dict(source=2, radius=3.0, edges=[[-20.0, 20.0, 0.0]]))])
for case in sys.argv[1:] or ['edges', 'control', 'edges-box']:
    path = WORK/f'rowpress-{case}.solid'; doc(path)
    with opened(path, f'rowpress-{case}') as w:
        w.press('Iso'); w.pressp('Fillet 2'); w.exact()
        if case != 'control':
            w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
        target = 'Box 1' if case == 'edges-box' else 'Fillet 1'
        w.pressp(target)
        print(case, 'pressed', target, '->', w.status(), '| visit open:', 'Cancel Edges' in w.buttons())
        print(case, 'name field', re.findall(r'text_field ="([^"]*)"', w.ui())[:1], 'panel', w.texts('selected', 'volume')[:3])
        w.rc('grab', f'out={WORK}/rowpress-{case}-before-delete.png')
        w.press('Delete'); print(case, 'Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete') or b == 'Cancel'])
        if 'Cancel' in w.buttons(): w.press('Cancel'); print(case, 'question cancelled')
        w.settled()
        d = w.save(); print('ROWPRESS', case, 'saved', [i['name'] for i in d['items']], flush=True)
