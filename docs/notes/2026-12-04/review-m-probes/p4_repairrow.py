import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
# M1's sibling: a repair visit (Use Pick on a failed Chamfer) and a row pressed in the tree, then Delete.
for case in ['usepick', 'control']:
    path = WORK/f'repairrow-{case}.solid'; shutil.copy(WORK/'plate.solid', path)
    with opened(path, f'repairrow-{case}') as w:
        w.settled(); w.press('Top')
        if case == 'usepick':
            w.pressp('Chamfer 1'); w.press('Use Pick'); print(case, 'Use Pick ->', w.status())
        w.pressp('Fillet 1'); print(case, 'pressed Fillet 1 ->', w.status(), '| name field', re.findall(r'text_field ="([^"]*)"', w.ui())[:1])
        w.press('Delete'); print(case, 'Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete ') or b == 'Cancel'])
        if 'Cancel' in w.buttons(): w.press('Cancel'); print(case, 'question cancelled')
        w.settled()
        d = w.save(); print('REPAIRROW', case, [i['name'] for i in d['items']], flush=True)
