# Review X: what lies under a few points of the bushing (Iso, Fit), by hovering while Circular waits.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
p = WORK/'hover.solid'; p.write_text(json.dumps(d))
PTS = [tuple(map(int, s.split(','))) for s in sys.argv[1:]]
with opened(p, 'hover') as w:
    w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.key('Escape'); w.press('Iso'); w.press('Fit')
    base = set(w.texts())
    for x, y in PTS:
        w.click(x, y); w.settled()
        print((x, y), w.status(), flush=True)
        w.key('Escape')
