# Review X: the designer's bushing saved with axis X (a world axis the person might choose): both builds.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
d = json.loads(Path(BUSH).read_text()); d['items'][-1]['pattern']['axis'] = 'x'
p = WORK/'axisx.solid'; p.write_text(json.dumps(d))
with opened(p, 'axisx') as w:
    w.expect('button "Circular Pattern 1'); w.pressp('Circular Pattern 1')
    w.until('an answer', lambda: (lambda b: b if b and 'checking' not in w.ui() else None)([x for x in w.buttons() if x.startswith('Circular Pattern 1')][0] if True else None))
    w.settled(); print('row', [x for x in w.buttons() if x.startswith('Circular Pattern 1')], '| status', w.status(), '| volume', w.volume())
