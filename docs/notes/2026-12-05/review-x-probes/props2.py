# Review X step 5, second half: rolled back to before the pattern (its own menu), the Axis field,
# Use Pick there, Roll Forward; then Revolve 1 renamed; then (files) the bore filled and resized.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
BORE, OUTER, FLAT = (548,505), (722,580), (500,560)
def axis_field(w):
    fl = fields(w.ui()); return fl[1][1] if len(fl) > 1 else None
def open_axis_list(w):
    t = w.ui(); m = re.findall(r'#([0-9a-f]+) button "Choose axis"', t)
    if not m: return None
    w.rc('ui', 'act', f'node={m[0]}', 'press', 'wait=1'); return menus(w)
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
def st(w, what, exact=True):
    w.settled(); v = w.exact() if exact else w.volume()
    print(f'PROPS {what}: status={w.status()!r} axis={axis_field(w)!r} volume={v} rows={[b for b in w.buttons() if b.startswith("Circular Pattern ")]}', flush=True)
p = WORK/'props2.solid'; p.write_text(json.dumps(d))
with opened(p, 'props2') as w:
    w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.press('Iso'); w.press('Fit')
    w.press('Circular Pattern'); w.expect('Cancel Circular Pattern'); w.click(*BORE)
    w.expect('button "Circular Pattern 1'); st(w, 'built')
    ms = rcrow(w, 'Circular Pattern 1'); w.menu('Roll Back'); w.settled(); print('   ', w.status())
    w.pressp('Circular Pattern 1'); w.settled()
    print('   rolled back, the row: axis', axis_field(w), '| fields', fields(w.ui())[:5], '| buttons', [b for b in w.buttons() if b in ('Use Pick', 'Choose axis', 'Roll Forward')])
    lst = open_axis_list(w); print('   list offers', lst)
    if lst and 'Use Pick' in lst:
        w.menu('Use Pick'); print('   Use Pick:', w.status()); w.click(*OUTER); w.settled(); print('   clicked outer:', w.status(), '| axis', axis_field(w))
    elif lst: w.key('Escape')
    if 'Roll Forward' in w.buttons(): w.press('Roll Forward')
    else:
        ms = rcrow(w, 'Circular Pattern 1'); print('   menu', ms)
    w.settled(); w.pressp('Circular Pattern 1'); st(w, 'rolled forward')
    doc = w.save(); print('   saved', doc['items'][-1]['pick_names'][0]['description'])
    w.pressp('Revolve 1'); field(w, 0, 'Bush'); w.settled(); print('   renamed:', w.status())
    w.pressp('Circular Pattern 1'); st(w, 'after Revolve 1 renamed Bush')
    print('   list offers', open_axis_list(w)); w.key('Escape')
    doc = w.save(); print('   saved after rename', doc['items'][-1]['pick_names'][0]['description'])
    shutil.copy(p, OUT/'props2-built.solid')
# The bore filled and the bore resized, by the file (Sketch 1's points 5 and 10 at v 0, or v 10).
src = json.loads((OUT/'props2-built.solid').read_text())
for tag, v in (('filled', 0.0), ('resized', 10.0)):
    dd = json.loads(json.dumps(src))
    for pt in dd['items'][0]['sketch']['points']:
        if pt['id'] in (5, 10): pt['at'][1] = v
    q = WORK/f'props2-{tag}.solid'; q.write_text(json.dumps(dd))
    try:
        with opened(q, f'props2-{tag}') as w:
            w.expect('button "Circular Pattern 1'); lab = w.pressp('Circular Pattern 1'); w.settled()
            try: v2 = w.exact()
            except AssertionError: v2 = 'no exact: ' + str(w.volume())
            print(f'PROPS bore {tag}: row={lab!r} status={w.status()!r} axis={axis_field(w)!r} volume={v2}', flush=True)
    except Exception as e: print('PROPS', tag, 'ERROR', repr(e)[:300])
