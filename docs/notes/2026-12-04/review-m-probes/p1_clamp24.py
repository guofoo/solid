import sys, json, re, shutil, math, subprocess
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
path = WORK/'clamp24.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/clamp-built.solid', path)
rows = ['Cut 1', 'Cut 2', 'Hole 1', 'Chamfer 1']
def enter(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
with opened(path, 'clamp24') as w:
    w.settled()
    w.pressp('Sketch 2'); w.press('Edit Sketch'); w.expect('Finish Sketch')
    b = [x for x in w.buttons() if '20' in x]; print('buttons with 20', b, flush=True)
    w.press(b[0]); print('fields', re.findall(r'text_field(?: ="[^"]*")?', w.ui()), flush=True)
    fields = re.findall(r'text_field(?: ="([^"]*)")?', w.ui())
    idx = next(i for i, f in enumerate(fields) if f in ('20', '20.0', 'Ø20'))
    enter(w, idx, '24'); w.expect(b[0].replace('20', '24'))
    w.press('Finish Sketch'); w.settled(); print('status', w.status(), flush=True)
    for r in rows:
        w.pressp(r); print('step24', r, w.exact(r), flush=True)
    w.pressp('Chamfer 1'); w.press('Edges')
    seen = []
    def edges_settled():
        t = w.ui(); l = [x.strip()[:200] for x in t.splitlines() if 'static_text' in x and ('edge' in x.lower() or 'lost' in x.lower() or 'checking' in x.lower())]
        if l not in seen: seen.append(l)
        return t if any('2 edges' in x for x in l) and not any('hecking' in x for x in l) else None
    t = w.until('Edges exact', edges_settled)
    print('EDGES seen', seen, flush=True)
    print('lost anywhere', 'lost' in t.lower(), 'Take Away Lost' in t, flush=True)
    w.press('Finish'); w.settled(); print('after Finish', w.status(), w.exact(), flush=True)
    d = w.save(); ch = next(i for i in d['items'] if i['name'] == 'Chamfer 1'); print('chamfer saved', json.dumps(ch.get('chamfer')), flush=True)
step = WORK/'clamp24.step'
env = {**os.environ, 'SOLID_DATA_DIR': str(OUT/'data/cli'), 'SOLID_LOCK_DIR': str(OUT/'locks/cli')}
r = subprocess.run([str(APP), '--export-step', str(step), str(path)], capture_output=True, text=True, timeout=HANG, env=env)
print('export', r.returncode, r.stdout.strip(), r.stderr.strip()[:500], flush=True)
with opened(step, 'clamp24-step') as w:
    w.until('imported', lambda: 'Imported' in (w.status() or ''))
    print('imported', w.status())
    w.press('clamp24'); print('step volume', w.exact('step volume'), flush=True)
