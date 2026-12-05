# Review X step 5: the face the axis names changed in size (bore 24 -> 20) or gone (its curve renamed
# to one that is not there), by the file; both builds. And rolled back before the pattern (main too).
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
src = json.loads(Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/branch/props2-built.solid').read_text())
def axis_field(w):
    fl = fields(w.ui()); return fl[1][1] if len(fl) > 1 else None
cases = {}
dd = json.loads(json.dumps(src))
for c in dd['items'][0]['sketch']['constraints']:
    if c.get('value') == 24.0: c['value'] = 20.0
cases['resized'] = dd
dd = json.loads(json.dumps(src)); pn = dd['items'][-1]['pick_names'][0]
pn['faces'][0]['curve'] = 99
cases['gone'] = dd
for tag, doc in cases.items():
    q = WORK/f'p3-{tag}.solid'; q.write_text(json.dumps(doc))
    try:
        with opened(q, f'p3-{tag}') as w:
            w.expect('button "Circular Pattern 1'); w.pressp('Circular Pattern 1')
            def done():
                t = w.ui()
                if 'checking' in t or 'Building' in (w.status() or ''): return None
                return [b for b in w.buttons() if b.startswith('Circular Pattern 1')]
            lab = w.until('answer', done)
            print(f'P3 {tag}: row={lab} status={w.status()!r} axis={axis_field(w)!r} volume={w.volume()}', flush=True)
            fl = fields(w.ui()); print('   fields', fl[:4], '| Use Pick' if 'Use Pick' in w.buttons() else '')
    except Exception as e: print('P3', tag, 'ERROR', repr(e)[:300], flush=True)
