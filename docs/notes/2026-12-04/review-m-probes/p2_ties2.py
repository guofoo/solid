import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
path = WORK/'ties.solid'   # the point tied to the box's front edge by p2_ties.py, depth back at 30
def fields(w): return re.findall(r'text_field(?: ="([^"]*)")?', w.ui())
def enter(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
with opened(path, 'ties2') as w:
    w.settled(); w.press('Box 1'); print('fields', fields(w)[:5]); i = fields(w).index('30'); enter(w, i, '40'); w.settled()
    print('deeper ->', w.status(), [b for b in w.buttons() if 'Sketch' in b][-3:], flush=True)
    w.press('Sketch 1'); print('sketch 1 ->', w.status(), w.texts()[-6:])
    w.press('Edit Sketch'); print('edit ->', w.status(), flush=True)
    w.rc('grab', f'out={WORK}/ties-deeper-edit.png')
    w.press('Finish Sketch'); w.settled(); print('finish ->', w.status())
    d = w.save(); s = d['items'][0]['sketch']; print('saved', s['points'], s.get('part_curves'), [i.get('shape') for i in d['items'] if i.get('shape')], flush=True)
