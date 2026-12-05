# Review X: an older document whose Circular Pattern turns about a STRAIGHT edge, made on main by
# picking the edge with the seed; then (mode open) opened on this build: volume, bytes after Save.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
import hashlib
mode = sys.argv[1]
SRC = OUT.parent/'straight-main.solid'
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:12]
if mode == 'make':
    items = [box(1, 'Box 1', 40., 20., 30., (0., 10., 0.)),
             item(2, 'Hole 1', hole=dict(source=1, diameter=4.0, depth=None, at=dict(point=[10.0, 20.0, 5.0], normal=[0.0, 1.0, 0.0])))]
    p = fixture('straight', items)
    with opened(p, 'straight-make') as w:
        w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.press('Iso'); w.press('Fit')
        x, y, ww, hh = w.canvas(); found = None
        for yy in range(y+hh//2-150, y+hh//2+150, 6):
            for xx in (x+ww//2-120, x+ww//2, x+ww//2+120):
                w.click(xx, yy); s = w.status() or ''
                if ' edge' in s and 'Hole' not in s: found = (xx, yy, s); break
                w.key('Escape')
            if found: break
        print('edge found', found)
        w.key('Escape'); w.press('Hole 1'); w.click(found[0], found[1], shift=True); print('picked', w.status())
        w.press('Circular Pattern'); w.settled(); print('pressed', w.status())
        print('volume', w.exact()); doc = w.save(); print('saved', json.dumps(doc['items'][-1])[:500])
        shutil.copy(p, SRC)
else:
    p = WORK/'straight-open.solid'; shutil.copy(SRC, p); orig = sha(p)
    with opened(p, 'straight-open') as w:
        w.expect('button "Circular Pattern 1'); print('label', w.pressp('Circular Pattern 1')); print('volume', w.exact())
        print('status', w.status()); print('fields', fields(w.ui())[:4])
        w.key('KeyS', 'logo=1'); w.until('saved', lambda: 'Saved' in w.ui()); print('bytes', 'same' if sha(p) == orig else 'CHANGED')
