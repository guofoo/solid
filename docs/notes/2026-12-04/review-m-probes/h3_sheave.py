import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
path = WORK/'h3-sheave.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid', path)
def fields(w): return re.findall(r'text_field(?: ="([^"]*)")?', w.ui())
with opened(path, 'h3-sheave') as w:
    w.settled()
    for r in ['Cut 2', 'Hole 1', 'Hole 2', 'Hole 3']:
        w.pressp(r); print(r, w.exact())
    w.pressp('Hole 3'); print('hole3 panel', fields(w)[:12])
    w.press('Circular Pattern'); print('circ ->', w.status())
    w.until('the pattern row', lambda: any(b.startswith('Circular Pattern 1') for b in w.buttons())); w.settled()
    print('after', w.status(), fields(w)[:10])
    fl = fields(w)
    if '4' not in fl[:4]:
        i = next(k for k, f in enumerate(fl) if f and f.isdigit() and k > 0)
        node = w.rc('ui', 'find', 'role=text_field', f'nth={i}'); m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        w.rc('ui', 'type', f'node={m[1]}', 't=4', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey'); w.settled(); print('count set ->', w.status(), fields(w)[:8])
    w.pressp('Circular Pattern 1'); print('volume', w.exact())
    print('rows', [b for b in w.buttons() if re.match(r'(Hole|Circular)', b)])
    print('panel', [re.sub(r' \d+,\d+ \d+x\d+.*', '', l.strip()) for l in w.ui().splitlines() if 'static_text' in l and re.search(r'cut|cop|mm3|lands|void|Count|Axis', l)])
    w.save()
