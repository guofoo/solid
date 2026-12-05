# Review X2 side steps. revolve: the knob profile (by-hand-4/knob.solid) revolved 270 deg, so its
# axis line is a real straight edge; whole body, the axis edge clicked: every copy turns about the
# seed's own axis but the cut faces move, so it builds; 6 copies -> the full knob by hand 8137.5 pi =
# 25564.821. deleted: the older straight-edge document with a Fillet on Box 1 before Hole 1, so the
# named axis edge is gone: what the row says.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
def answer(w):
    w.until('an answer', lambda: (w.status() or '') and 'Building' not in w.status()); return w.status()
case = sys.argv[1]
AX = lambda k: 'Line 6' in k or ('start' in k.lower() and 'end' in k.lower())
if case == 'revolve':
    d = json.loads(Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4/knob.solid').read_text())
    d['items'][0]['sketch']['points'][5]['at'] = [0.0, 24.0]
    d['items'][1]['revolve']['angle'] = 270.0
    p = WORK/'side-revolve.solid'; p.write_text(json.dumps(d))
    with opened(p, 'side-revolve') as w:
        w.expect('button "Revolve 1'); print('   seed exact', w.pressp('Revolve 1'), w.exact(), '(hand 0.75 x 25564.821 = 19173.616)')
        x, y, ww, hh = w.canvas(); seen = {}
        for view in ('Iso', 'Front', 'Top'):
            w.press(view); w.press('Fit'); w.settled()
            for yy in range(y+hh//4, y+3*hh//4, 12):
                for xx in range(x+ww//4, x+3*ww//4, 12):
                    w.click(xx, yy); s = w.status() or ''
                    if 'edge' in s and s not in seen: seen[s] = (view, xx, yy)
                    w.key('Escape')
                    if any(AX(k) for k in seen): break
                if any(AX(k) for k in seen): break
            if any(AX(k) for k in seen): break
        for s, v in seen.items(): print('   EDGE', v, s)
        hit = [(s, v) for s, v in seen.items() if AX(s)]
        if hit:
            s, (view, xx, yy) = hit[0]; w.press(view); w.press('Fit'); w.settled()
            w.pressp('Revolve 1'); w.press('Circular Pattern'); print('   pressed:', answer(w))
            w.click(xx, yy); print('   clicked', s, '->', answer(w))
            rows = [b for b in w.buttons() if b.startswith('Circular Pattern ')]
            print('SIDE revolve rows', rows, 'volume', w.exact() if rows else None, '(hand 25564.821)', 'axis', fields(w.ui())[1:2])
        else: print('SIDE revolve: no Line 6 edge found by clicking')
elif case == 'deleted':
    d = json.loads(Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/straight-main.solid').read_text())
    fil = dict(id=4, name='Fillet 1', position=[0.,0.,0.], rotation=[0.,0.,0.], color=[204,176,136], visible=True,
               fillet=dict(source=1, radius=2.0, edges=[[0.0, 20.0, -15.0], [0.0, 20.0, 15.0]]))
    d['items'].insert(1, fil); d['items'][2]['hole']['source'] = 4; d['next_id'] = 5
    p = WORK/'side-deleted.solid'; p.write_text(json.dumps(d))
    with opened(p, 'side-deleted') as w:
        w.expect('button "Circular'); 
        for r in ('Fillet 1', 'Hole 1', 'Circular Pattern 1'):
            lab = w.pressp(r)
            try: v = w.exact()
            except AssertionError: v = 'no exact ' + str(w.volume())
            print(f'SIDE deleted {r}: label={lab!r} volume={v} status={(w.status() or "")[:300]!r} axis={fields(w.ui())[1:2]}')
