# Review X2: the knob profile revolved 270 and 360 degrees, Revolve 1's exact volume on this build.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/x2')
from special import *
import math
for ang in (270.0, 360.0):
    d = json.loads(Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4/knob.solid').read_text())
    d['items'][0]['sketch']['points'][5]['at'] = [0.0, 24.0]; d['items'][1]['revolve']['angle'] = ang
    p = WORK/f'knob{int(ang)}.solid'; p.write_text(json.dumps(d))
    with opened(p, f'knob{int(ang)}') as w:
        w.expect('button "Revolve 1'); w.pressp('Revolve 1'); print('KNOB', int(ang), w.exact(), 'hand', round(8137.5*math.pi*ang/360, 3), flush=True)
