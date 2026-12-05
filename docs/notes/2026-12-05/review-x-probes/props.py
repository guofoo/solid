# Review X step 5: after it is built. The bushing's pattern about the bore (made by the click);
# Properties' Axis field: what it names and offers; X and back (one undo step each); Use Pick on the
# outer face; Use Pick refused on a flat face; rolled back before it and forward; Revolve 1 renamed.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
BORE, OUTER, FLAT = (548,505), (722,580), (500,560)
def axis_field(w):
    fl = fields(w.ui()); return fl[1][1] if len(fl) > 1 else None
def open_axis_list(w):
    t = w.ui(); m = re.findall(r'#([0-9a-f]+) button "Choose axis"', t)
    if not m: return None
    w.rc('ui', 'act', f'node={m[0]}', 'press', 'wait=1'); return menus(w)
def state(w, what):
    w.settled(); v = w.exact()
    print(f'PROPS {what}: status={w.status()!r} axis={axis_field(w)!r} volume={v} rows={[b for b in w.buttons() if b.startswith("Circular Pattern ")]}', flush=True)
p = WORK/'props.solid'; p.write_text(json.dumps(d))
with opened(p, 'props') as w:
    w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.press('Iso'); w.press('Fit')
    w.press('Circular Pattern'); w.expect('Cancel Circular Pattern'); w.click(*BORE)
    w.expect('button "Circular Pattern 1'); state(w, 'built about the bore')
    print('   list offers', open_axis_list(w))
    w.menu('X'); state(w, 'X chosen')
    w.press('Undo'); state(w, 'Undo (one step)')
    w.press('Redo'); state(w, 'Redo')
    w.press('Undo'); state(w, 'Undo again')
    open_axis_list(w); w.menu('Use Pick'); print('   Use Pick said', w.status(), '| lit', four(w, 'pp1')['lit'])
    w.click(*FLAT); print('   flat face during Use Pick:', w.status(), '| waiting', 'Use Pick' in w.status() or '')
    w.click(*OUTER); state(w, 'Use Pick on the outer face')
    w.press('Undo'); state(w, 'Undo of Use Pick')
    doc = w.save(); print('   saved', json.dumps(doc['items'][-1]['pick_names'][0]['description']), doc['items'][-1]['pattern'])
    # Roll back before the pattern: the row menu of Hole 1.
    ms = rcrow(w, 'Hole 1'); print('   Hole 1 menu', ms)
    if 'Roll Back' in ms:
        w.menu('Roll Back'); w.settled(); print('   rolled back:', w.status())
        w.pressp('Circular Pattern 1'); w.settled(); print('   pattern row while rolled back: axis', axis_field(w), '| status', w.status())
        print('   list offers', open_axis_list(w)); w.key('Escape')
        ms = rcrow(w, 'Circular Pattern 1'); print('   pattern menu', ms)
        for e in ('Roll Forward', 'Roll to End', 'Roll Back'):
            if e in ms: w.menu(e); break
        w.settled(); print('   forward:', w.status())
        w.pressp('Circular Pattern 1'); state(w, 'after rolling forward')
    # Rename Revolve 1: does the Axis field follow?
    w.pressp('Revolve 1'); field(w, 0, 'Bush'); w.settled(); print('   renamed:', w.status())
    w.pressp('Circular Pattern 1'); state(w, 'after Revolve 1 renamed Bush')
    doc = w.save(); print('   saved after rename', json.dumps(doc['items'][-1]['pick_names'][0]['description']))
