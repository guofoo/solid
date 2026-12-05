import sys, json, re, os
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
import mw
from pathlib import Path
if os.environ.get('APP_ROOT'):
    mw.APP = Path(os.environ['APP_ROOT'])/'target/release/solid'; mw.REMOTE = Path(os.environ['APP_ROOT'])/'target/release/solid-remote'
from four import *
from p6b_upto import it, bx, circle, row_xy, props
TAG = os.environ.get('TAG', 'branch')
for case in sys.argv[1:] or ['delete']:
    path = WORK/f'p6c-{TAG}-{case}.solid'
    path.write_text(json.dumps(dict(format='solid-document', version=13, units='mm', next_id=4, items=[bx(1, 'Stock', (50, 40, 30)), circle(2, 'Boss profile', [0, 0], 4, z=15), circle(3, 'Boss 2 profile', [15, 10], 3, z=15)])))
    with opened(path, f'p6c-{TAG}-{case}') as w:
        w.settled()
        for prof, onto in [('Boss profile', 'Stock'), ('Boss 2 profile', 'Union 1')]:
            w.press(prof); x, y = row_xy(w, onto); w.rc('mouse', 'k=move', f'x={x}', f'y={y}', 'wait=1'); w.rc('mouse', 'k=click', f'x={x}', f'y={y}', 'shift=1', 'wait=1')
            w.press('Extrude'); w.settled(); print('  extrude ->', w.status())
        print('  tree', [b for b in w.buttons() if re.match(r'(Stock|Union|Extrude|Boss)', b)])
        before = [i['name'] for i in w.save()['items']]
        w.pressp('Union 1'); w.press('Select'); w.press('Front'); w.press('Fit')
        x, y, ww, hh = w.canvas(); w.click(int(x + ww*0.427), int(y + hh*0.426)); print('  click ->', w.status())
        f = four(w, f'p6c-{TAG}-{case}'); pa = props(w)
        w.press('Delete'); said = w.status(); q = [b for b in w.buttons() if re.match(r'Delete (\d+|.* only)$', b)]
        if 'Cancel' in w.buttons() and q:
            qt = [t for t in w.texts('?') if '?' in t][:1]; w.press('Cancel'); said = f'QUESTION {qt} {q} (cancelled)'
        w.settled(); after = [i['name'] for i in w.save()['items']]
        print(f'TIP {TAG} {case}: status={f["status"]!r} lit={f["lit"]} props={pa} | Delete -> {said!r} | gone={[n for n in before if n not in after]}', flush=True)
