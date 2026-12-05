import sys, json, re, shutil, math, subprocess
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
path = WORK/'clamp.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/clamp-built.solid', path)
rows = ['Extrude 1', 'Cut 1', 'Extrude 3', 'Cut 2', 'Hole 1', 'Chamfer 1']
def enter(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
with opened(path, 'clamp') as w:
    w.settled()
    for r in rows:
        w.pressp(r); print('step', r, w.exact(r))
    # The bore: find the sketch with a 20 diameter.
    for s in ['Sketch 1', 'Sketch 2', 'Sketch 3']:
        w.pressp(s); w.press('Edit Sketch')
        dims = [b for b in w.buttons() if 'Ø' in b or 'Radius' in b]
        print(s, 'dims', dims)
        hit = [b for b in dims if 'Ø20 mm' in b]
        if hit:
            w.press(hit[0]); enter(w, 2, '24'); w.expect(hit[0].replace('Ø20', 'Ø24'))
            w.press('Finish Sketch'); break
        w.press('Finish Sketch')
    w.settled()
    print('after 24 status', w.status())
    for r in rows:
        w.pressp(r); print('step24', r, w.exact(r))
    w.pressp('Chamfer 1')
    w.press('Edges')
    seen = []
    def edges_settled():
        t = w.ui(); l = [x.strip()[:200] for x in t.splitlines() if 'static_text' in x and ('edge' in x.lower() or 'lost' in x.lower() or 'checking' in x.lower())]
        if l not in seen: seen.append(l)
        return t if any('2 edges' in x for x in l) and not any('hecking' in x for x in l) else None
    t = w.until('Edges exact', edges_settled)
    print('EDGES seen', seen)
    print('lost anywhere', 'lost' in t.lower(), 'Take Away Lost' in t)
    b = [x for x in w.buttons() if 'Cancel' in x or 'Finish' in x]; print('edge buttons', b)
    w.press('Cancel Edges') if 'Cancel Edges' in b else w.key('Escape')
    d = w.save()
    ch = next(i for i in d['items'] if i['name'] == 'Chamfer 1'); print('chamfer saved', json.dumps(ch.get('chamfer'))[:400])
step = WORK/'clamp.step'
r = subprocess.run([str(APP), '--export-step', str(step), str(path)], capture_output=True, text=True, timeout=HANG, env={**os.environ, 'SOLID_DATA_DIR': str(OUT/'data/cli'), 'SOLID_LOCK_DIR': str(OUT/'locks/cli')})
print('export', r.returncode, r.stdout.strip(), r.stderr.strip()[:500])
stl = WORK/'clamp-from-step.stl'
r = subprocess.run([str(APP), '--export-stl', str(stl), str(step)], capture_output=True, text=True, timeout=HANG, env={**os.environ, 'SOLID_DATA_DIR': str(OUT/'data/cli'), 'SOLID_LOCK_DIR': str(OUT/'locks/cli')})
print('read back', r.returncode, r.stdout.strip(), r.stderr.strip()[:500])
with opened(step, 'clamp-step') as w:
    w.settled(); print('step opened', w.status(), [b for b in w.buttons() if re.match(r'(Part|Solid|Body|Import|clamp)', b)])
    names = [b for b in w.buttons() if 'clamp' in b.lower() or 'Part' in b or 'Solid' in b]
    if names: w.press(names[-1])
    print('step volume', w.exact('step volume'))
