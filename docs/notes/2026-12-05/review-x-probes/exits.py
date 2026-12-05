# Review X step 4: every way of leaving Circular Pattern's wait for its axis, on the bushing.
# Hole 1 selected (the person's), Circular Pattern pressed: it waits. Then the exit; then what is
# said, which rows are lit (blue = selected), Properties' name, whether it still waits, the tree.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
BUSH = '/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid'
d = json.loads(Path(BUSH).read_text()); d['items'] = [i for i in d['items'] if i['id'] != 8]; d['next_id'] = 8
FLAT = (430, 520)    # the flange's front face (Iso, Fit)
def tree(w): return [b for b in w.buttons() if b.split(' (')[0] in ('Part 1','Revolve 1','Sketch 1','Fillet 1','Cut 1','Revolve 2','Sketch 2','Hole 1') or b.startswith('Circular Pattern ')]
def menu_cmd(w):
    ms = rcrow(w, 'Revolve 1'); print('   row menu:', ms)
    for e in ('Hide', 'Suppress', 'Roll Back', 'Measure', 'Rename'):
        if e in ms: w.menu(e); return e
def ret_field(w):
    fl = fields(w.ui()); print('   fields', fl[:4]); field(w, 1, '7')
EXITS = {
    'escape': lambda w: w.key('Escape'),
    'cancel_button': lambda w: w.press('Cancel Circular Pattern'),
    'other_tool_fillet': lambda w: w.press('Fillet'),
    'linear_pattern': lambda w: w.press('Linear Pattern'),
    'mirror': lambda w: w.press('Mirror'),
    'circular_again': lambda w: w.press('Circular Pattern'),
    'menu_command': menu_cmd,
    'delete_cancel': lambda w: print('   delete:', do_delete(w, 'key', 'cancel')),
    'undo': lambda w: w.press('Undo'),
    'undo_key': lambda w: w.key('KeyZ', 'logo=1'),
    'tree_row': lambda w: rr(w, 'Revolve 1'),
    'tree_row_shift': lambda w: rr(w, 'Revolve 1', True),
    'return_in_field': ret_field,
    'return_key': lambda w: w.key('ReturnKey'),
    'sketch_front': lambda w: w.press('Sketch Front'),
    'save_key': lambda w: (w.key('KeyS', 'logo=1'), w.until('saved', lambda: 'Saved' in w.ui())),
    'empty_click': lambda w: empty(w),
    'flat_face_click': lambda w: w.click(*FLAT),
    'view_iso_fit': lambda w: (w.press('Top'), w.press('Fit')),
    'same_again': lambda w: w.press(TOOL),
    'roll_back_button': lambda w: w.press('Roll Back'),
}
TOOL = os.environ.get('TOOL', 'Circular Pattern'); CANCEL = 'Cancel Circular Pattern' if TOOL == 'Circular Pattern' else 'Choose mirror plane'
only = sys.argv[1:] or list(EXITS)
for name in only:
    p = WORK/f'ex-{TOOL[:3]}-{name}.solid'; p.write_text(json.dumps(d))
    try:
        with opened(p, f'ex-{TOOL[:3]}-'+name) as w:
            w.expect('button "Hole 1"'); w.press('Hole 1'); w.exact(); w.press('Iso'); w.press('Fit')
            w.press(TOOL); w.expect(CANCEL)
            b = four(w, f'ex-{name}-b')
            EXITS[name](w); w.settled()
            a = four(w, f'ex-{name}-a')
            waiting = CANCEL in w.ui()
            print(f'EXIT {name}: before lit={b["lit"]} props={b["properties"]} | after status={a["status"]!r} lit={a["lit"]} props={a["properties"]} waiting={waiting} tree={tree(w)}', flush=True)
            if 'Sketch' in (a['status'] or '') or name == 'sketch_front': w.key('Escape'); w.key('Escape')
    except Exception as e:
        traceback.print_exc(); print('EXIT', name, 'PROBE ERROR', repr(e)[:200], flush=True)
