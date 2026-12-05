# Review X: the designer's bushing, branch beside main. Save before; Circular Pattern; Save while it waits
# (bytes the same?); the bore clicked (branch) or what main builds; volume; save; reopen; save; bytes.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from lib import *
from special import fields
import hashlib
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:12]
BORE = tuple(map(int, os.environ.get('BORE', '548,505').split(',')))
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
p = WORK/'bush2.solid'; p.write_text(json.dumps(d))
with opened(p, 'bush2') as w:
    w.expect('button "Hole 1"')
    w.press('Hole 1'); print('exact seed', w.exact())
    w.press('Iso'); w.press('Fit')
    w.save(); base = sha(p); print('saved before', base)
    w.press('Circular Pattern')
    w.until('a word', lambda: w.status() and 'Building' not in w.status() and 'checking' not in w.ui())
    print('STATUS after press:', w.status())
    print('rows', [l.split('"')[1] for l in w.ui().splitlines() if 'button "Circular Pattern 1' in l])
    w.rc('grab', f'out={OUT}/bush2-after-press.png')
    if 'Circular Pattern of' in (w.status() or ''):
        # Save while it waits (Save is a command: it may end the wait); bytes the same?
        w.key('KeyS', 'logo=1'); w.until('saved', lambda: 'Saved' in w.ui())
        print('Save while waiting: status', w.status(), '| bytes', sha(p), 'same' if sha(p) == base else 'CHANGED')
        print('still waiting?', 'Cancel Circular Pattern' in w.ui())
        if 'Cancel Circular Pattern' not in w.ui():
            w.press('Hole 1'); w.press('Circular Pattern'); w.expect('Cancel Circular Pattern')
        w.click(*BORE)
        w.until('built', lambda: 'Circular Pattern 1' in w.ui() or 'Circular Pattern of' not in (w.status() or 'x'))
        print('STATUS after bore click:', w.status())
    print('volume exact', w.exact())
    print('STATUS', w.status())
    print('props', [f for f in fields(w.ui())][:8])
    w.rc('grab', f'out={OUT}/bush2-built.png')
    w.press('Front'); w.press('Fit'); w.rc('grab', f'out={OUT}/bush2-front.png')
    doc = w.save(); s1 = sha(p)
    print('saved pattern', json.dumps(doc['items'][-1])[:400])
with opened(p, 'bush2b', data='bush2') as w:
    w.expect('button "Circular Pattern 1"')
    w.press('Circular Pattern 1'); print('reopened volume', w.exact()); print('STATUS', w.status())
    w.save(); print('bytes after reopen+save', 'same' if sha(p) == s1 else 'CHANGED', s1, sha(p))
