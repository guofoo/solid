# Review X: the designer's bushing, first look: Hole 1, Iso, Fit, Circular Pattern; words, frame.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from lib import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
import hashlib
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:12]
# The designer's file holds Circular Pattern 1 already; take it out for a fresh press.
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
p = WORK/'bush-fresh.solid'; p.write_text(json.dumps(d))
with opened(p, 'bush1') as w:
    w.expect('button "Hole 1"')
    w.press('Hole 1'); print('exact seed', w.exact())
    w.press('Iso'); w.press('Fit')
    before = sha(p)
    w.press('Circular Pattern')
    w.until('a word', lambda: w.status() and 'Building' not in w.status())
    print('STATUS', w.status())
    print('TEXTS', w.texts('Circular', 'axis'))
    print('BUTTONS', [b for b in w.buttons() if 'axis' in b.lower() or 'Circular' in b])
    w.rc('grab', f'out={OUT}/bush1-wait.png')
    print('canvas', w.canvas())
    print('names', [l for l in w.ui().splitlines() if 'button "' in l and ('Pattern' in l)])
