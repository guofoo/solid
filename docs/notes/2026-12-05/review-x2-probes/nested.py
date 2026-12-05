# Review X2: b95e7ec4. The designer's bushing turned (Hole 1 rotation 29, 17, 0); a pair of Hole 1
# 60 degrees apart about the bore, then three of the pair 120 degrees apart about the bore. Six
# drills on the bolt circle: by hand 42229.9156 (the turn changes no volume). Unturned too.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
bore = json.loads(Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/branch/props2-built.solid').read_text())['items'][-1]['pick_names'][0]
bore = json.loads(json.dumps(bore).replace('Bush', 'Revolve 1'))
def doc(turned):
    d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]
    if turned: d['items'][-1]['rotation'] = [29.0, 17.0, 0.0]
    base = dict(position=[0.,0.,0.], rotation=[0.,0.,0.], color=[204,176,136], visible=True, suppressed=False)
    d['items'].append(dict(id=8, name='Pair', pick_names=[bore], pattern=dict(source=7, whole_body=False, type='circular_pick', angle=60.0, count=2), **base))
    d['items'].append(dict(id=9, name='Ring', pick_names=[bore], pattern=dict(source=8, whole_body=False, type='circular_pick', angle=360.0, count=3), **base))
    d['next_id'] = 10; return d
for turned in (True, False):
    tag = 'nested-' + ('turned' if turned else 'square')
    p = WORK/(tag+'.solid'); p.write_text(json.dumps(doc(turned)))
    try:
        with opened(p, tag) as w:
            w.expect('button "Ring'); out = {}
            for row in ('Pair', 'Ring'):
                lab = w.pressp(row)
                try: v = w.exact()
                except AssertionError: v = 'no exact: ' + str(w.volume())
                out[row] = (lab, v, (w.status() or '')[:200])
            w.rc('grab', f'out={OUT}/{tag}.png')
            print('NESTED', tag, out, flush=True)
    except Exception as e: print('NESTED', tag, 'ERROR', repr(e)[:300], flush=True)
