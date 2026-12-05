# Review Q part 3: one step to the side of the table. A tool opened and given a pick, left by an exit
# the table's lists lack; then the four, Delete (key) and Shift+Delete, each against the saved file.
from lib import *

FX = lambda: [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]])),
              box(3, 'Box 2', 20, 20, 20, (45., 10., 0.)), rect_sketch(4, 'Sketch 1')]
NAMES = ['Box 1', 'Fillet 1', 'Box 2', 'Sketch 1']

def colours(w, tag):
    """Each tree row's colour at its right end: blue (selected), amber (picked) or plain, with the pixel."""
    path = WORK/(tag+'.png'); w.rc('grab', f'out={path}')
    W_, H, bpp, rows = png_pixels(path); sx = W_/1320; out = {}
    for m in re.finditer(r'button "([^"]*)" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)', w.ui()):
        name, x, y, ww, hh = m[1], *map(int, m.groups()[1:])
        if x < 40 or x > 230 or y < 130: continue
        px, py = int((x+ww-6)*sx), int((y+hh//2)*sx)
        r, g, b = rows[py][px*bpp:px*bpp+3]
        kind = 'blue' if b > r+12 else 'amber' if r > b+55 else 'red' if (r > g+20 and r > b+20) else 'plain'
        out[name] = (kind, (r, g, b))
    return out

def amber(w, tag): return [n for n, (k, _) in colours(w, tag).items() if k == 'amber']

def B1(w): return w.b1
def B2(w): return w.b2

def calibrate(w):
    w.key('Escape'); w.press('Top'); w.press('Fit'); x, y = w.centre()
    w.b1, w.b2 = (x-80, y), (x+160, y)

# Tools: each opens and makes one pick.
def t_fillet(w): w.press('Fillet'); w.click(*w.b1)
def t_linear(w): w.press('Linear Pattern'); row(w, 'Box 2')
def t_circular(w): w.press('Circular Pattern'); row(w, 'Box 2')
def t_mirror(w): w.press('Mirror'); row(w, 'Box 2')
def t_plane(w): w.press('Plane'); w.click(*w.b1, shift=True)
def t_shell(w): w.press('Shell'); w.click(*w.b1)
def t_hole(w): w.press('Hole'); w.click(*w.b1)
def t_cut(w): w.press('Extrude Cut'); row(w, 'Sketch 1')
def t_revolve(w): w.press('Revolve'); row(w, 'Sketch 1')
def t_edges(w): row(w, 'Fillet 1'); w.press('Edges'); w.until('edges', lambda: 'Click an edge' in (w.status() or ''))
def t_measure(w): w.press('Measure'); w.click(*w.b1); w.click(*w.b2)
def t_chamfer(w): w.press('Chamfer'); w.click(*w.b1)
TOOLS = dict(fillet=t_fillet, linear=t_linear, circular=t_circular, mirror=t_mirror, plane=t_plane, shell=t_shell,
             hole=t_hole, cut=t_cut, revolve=t_revolve, edges=t_edges, measure=t_measure, chamfer=t_chamfer)

def rowmenu(item):
    def f(w):
        ms = rcrow(w, 'Fillet 1'); w.menu(item)
        if item == 'Rename': w.key('Escape')
        if item == 'Delete' and question(w): w.press('Cancel')
    f.__name__ = 'rowmenu-'+item.replace(' ', ''); return f

def facemenu(item):
    def f(w):
        ms = rcview(w, *w.b2)
        if item not in ms: raise AssertionError(('face menu', ms))
        w.menu(item)
        if item == 'Delete this feature' and question(w): w.press('Cancel')
    f.__name__ = 'facemenu-'+item.replace(' ', ''); return f

def x_dbl(w): dbl(w, 'Box 2')
def x_dbl_own(w): dbl(w, 'Fillet 1')
def x_undo(w): w.press('Undo')
def x_undo_key(w): w.key('KeyZ', 'logo=1')
def x_redo(w): w.press('Undo'); w.press('Redo')
def x_save(w): w.key('KeyS', 'logo=1'); w.until('saved', lambda: 'Saved' in (w.status() or '') or 'Saved' in w.ui())
def x_key_move(w): w.key('KeyW')
def x_key_q(w): w.key('KeyQ')
def x_fit(w): w.key('KeyF')
def x_view(w): w.press('Iso')
def x_viewtop(w): w.press('Top')
def x_sketch(w): w.press('Sketch Front'); w.key('Escape'); w.key('Escape')
def x_editsketch(w): row(w, 'Sketch 1'); w.press('Edit Sketch'); w.press('Finish Sketch')
def x_same_face(w): w.click(*w.b1)
def x_same_row(w): row(w, 'Box 2')
def x_shift_face(w): w.click(*w.b2, shift=True)
def x_head(w): row(w, 'Part 2')
def x_rollback(w): w.press('Roll Back')
def x_select(w): w.press('Select')
def x_rotate(w): w.press('Rotate')
def x_return(w): w.key('ReturnKey')
EXITS = dict(dbl=x_dbl, dblown=x_dbl_own, undo=x_undo, undokey=x_undo_key, redo=x_redo, save=x_save, keyW=x_key_move, keyQ=x_key_q,
             keyF=x_fit, iso=x_view, top=x_viewtop, sketchfront=x_sketch, editsketch=x_editsketch, sameface=x_same_face,
             samerow=x_same_row, shiftface=x_shift_face, head=x_head, rollback=x_rollback, select=x_select, rotate=x_rotate,
             **{f'rm-{i}': rowmenu(i) for i in ('Edit Edges', 'Suppress', 'Roll Back', 'Delete', 'Rename', 'Hide', 'Rebuild')},
             **{f'fm-{i}': facemenu(i) for i in ('Sketch on Face', 'Hole', 'Shell', 'Plane', 'Measure', 'Roll Back to before this feature',
                                                  'Delete this feature', 'Hide the part', 'Select Other')})

def verdict(f, said, q, gone, said2, q2, gone2):
    lit = [re.sub(r' \([^)]*\)$', '', n) for n in f['lit']]; st = f['status'] or ''; bad = []
    if len(lit) == 1 and f['properties'] and f['properties'][0] not in (lit[0],) and not lit[0].startswith('Part'):
        bad.append('props!=lit')
    if gone and not set(gone) <= set(lit): bad.append('Delete removed unlit '+str(gone))
    if gone and not all(n in st for n in gone) and len(gone) > 1: bad.append('Delete removed more than status named, unasked')
    if gone2: bad.append('Shift+Delete removed without asking '+str(gone2))
    if st.startswith('Selected') and lit and not any(n in st for n in lit): bad.append('status does not name lit')
    return 'HELD' if not bad else 'FAIL '+'; '.join(bad)

def case(tool, exit, tag=None):
    t = tag or f'p3-{tool}-{exit}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w)
        TOOLS[tool](w); s1 = w.status()
        EXITS[exit](w); w.settled()
        f = four(w, t); am = amber(w, t+'-c'); sx = f['status']
        base = names_saved(w); lost = [n for n in NAMES if n not in base]
        said, q, qt = do_delete(w, 'key', 'cancel'); w.settled(); after = names_saved(w); gone = [n for n in base if n not in after]
        said2 = q2 = gone2 = None
        if not gone:
            said2, q2, qt2 = do_delete(w, 'shift', 'cancel'); w.settled(); after2 = names_saved(w); gone2 = [n for n in base if n not in after2]
        v = verdict(f, said, q, gone, said2, q2, gone2)
        print(f'CASE {v} | {t}: tool-> {s1!r} | exit removed {lost} | status={f["status"]!r} lit={f["lit"]} amber={am} props={f["properties"]} | Delete-> {said!r} Q={q} gone={gone} | Shift-> {said2!r} Q={q2} gone={gone2}', flush=True)

PLAN = [
    ('fillet', 'dbl'), ('fillet', 'rm-Delete'), ('fillet', 'rm-Suppress'), ('fillet', 'fm-Delete this feature'), ('fillet', 'save'), ('fillet', 'sameface'),
    ('linear', 'dbl'), ('linear', 'rm-Edit Edges'), ('linear', 'rm-Roll Back'), ('linear', 'undokey'), ('linear', 'keyW'), ('linear', 'samerow'), ('linear', 'head'),
    ('mirror', 'fm-Plane'), ('mirror', 'rm-Hide'), ('mirror', 'iso'), ('mirror', 'sketchfront'), ('mirror', 'dblown'),
    ('plane', 'fm-Sketch on Face'), ('plane', 'fm-Select Other'), ('plane', 'redo'), ('plane', 'keyQ'), ('plane', 'sameface'), ('plane', 'rm-Rename'),
    ('shell', 'fm-Hole'), ('shell', 'fm-Measure'), ('shell', 'rollback'), ('shell', 'editsketch'), ('shell', 'shiftface'),
    ('hole', 'fm-Shell'), ('hole', 'top'), ('hole', 'rm-Rebuild'), ('hole', 'undo'),
    ('cut', 'dbl'), ('cut', 'fm-Hide the part'), ('cut', 'save'), ('cut', 'keyF'), ('cut', 'rm-Delete'),
    ('revolve', 'fm-Roll Back to before this feature'), ('revolve', 'editsketch'), ('revolve', 'rm-Suppress'), ('revolve', 'select'),
    ('edges', 'dbl'), ('edges', 'fm-Delete this feature'), ('edges', 'rm-Delete'), ('edges', 'rotate'), ('edges', 'save'),
    ('measure', 'dbl'), ('measure', 'rm-Delete'), ('measure', 'keyW'), ('measure', 'sameface'), ('measure', 'head'),
    ('circular', 'fm-Delete this feature'), ('circular', 'rm-Edit Edges'), ('chamfer', 'rm-Roll Back'), ('chamfer', 'dbl'),
]

if __name__ == '__main__':
    sel = sys.argv[1:]
    for tool, exit in PLAN:
        if sel and not any(s in f'{tool}-{exit}' for s in sel): continue
        wrap(case, tool, exit)
