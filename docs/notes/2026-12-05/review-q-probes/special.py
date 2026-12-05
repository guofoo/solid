# Review Q part 3, the named sections: select first then press; Properties while a tool is open;
# Measure/Move; Use Pick's order; Delete's question; Shift+Delete; Hole that stays open.
from part3 import *

def field(w, i, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={i}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node); assert m, node
    assert 'handled:' in w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}')
    w.rc('key', 'c=ReturnKey', 'wait=1')

def state(w, tag):
    c = colours(w, tag); f = four(w, tag+'-4')
    return f"status={f['status']!r} lit={f['lit']} props={f['properties']} colours={ {k: v[0] for k, v in c.items() if v[0] != 'plain'} }"

def two_selected(w):
    row(w, 'Box 1'); rr(w, 'Box 2', shift=True)

def select_first(cmd, end):
    t = f'sf-{cmd.replace(" ", "")}-{end}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); two_selected(w)
        before = state(w, t+'-0'); n0 = names_saved(w)
        w.press(cmd); during = state(w, t+'-1')
        if end == 'escape': w.key('Escape')
        else: w.key('ReturnKey')
        w.settled(); after = state(w, t+'-2'); n1 = names_saved(w)
        print(f'SF {t}\n   before: {before}\n   during: {during}\n   after:  {after}\n   made={[n for n in n1 if n not in n0]} lost={[n for n in n0 if n not in n1]}', flush=True)

def props_edit(cmd):
    t = f'pe-{cmd.replace(" ", "")}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); row(w, 'Box 2')
        w.press(cmd); print('PE', t, 'during:', state(w, t+'-1'), flush=True)
        fs = fields(w.ui()); print('   fields:', fs[:6])
        # field 0 is the name in Properties when a row is shown
        try:
            field(w, 1, '33'); print('   after a field edit + Return:', state(w, t+'-2'), '| tool still open:', 'Cancel' in w.buttons(), flush=True)
        except Exception as e: print('   no field:', repr(e)[:200])
        said, q, qt = do_delete(w, 'key', 'cancel'); print('   Delete ->', said, q, '| saved:', names_saved(w), flush=True)

def fields(t): return [(m[1], m[2] or '') for m in re.finditer(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?', t)]

def measure_move():
    t = 'mm-measure'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w)
        w.press('Measure'); w.click(*w.b1); w.click(*w.b2); print('MM measure two faces:', state(w, t), flush=True)
        said, q, qt = do_delete(w, 'key', 'cancel'); print('   Delete ->', said, q, '| saved:', names_saved(w))
        said, q, qt = do_delete(w, 'shift', 'cancel'); print('   Shift+Delete ->', said, q, '| saved:', names_saved(w))
    for tool in ('Move', 'Rotate'):
        t = 'mm-'+tool; p = fixture(t, FX())
        with opened(p, t) as w:
            w.settled(); show(w, 'Fillet 1'); calibrate(w); w.click(*w.b2); print('MM', tool, 'face selected:', state(w, t+'-0'))
            w.press(tool); print('   ', tool, 'pressed:', state(w, t+'-1'), flush=True)
            said, q, qt = do_delete(w, 'key', 'cancel'); print('   Delete ->', said, q, '| saved:', names_saved(w), flush=True)

def usepick_words():
    src = Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-l-probes/win/face-line.solid')
    for order in ('old', 'new', 'nosecond'):
        t = 'up-'+order; p = copyof(t, src)
        with opened(p, t) as w:
            w.settled(); w.press('Top'); w.press('Sketch 1')
            print('UP', order, 'Sketch 1 shown:', state(w, t+'-0'), '| buttons:', [b for b in w.buttons() if 'Pick' in b or 'Replace' in b],
                  '| texts:', [x for x in w.texts('pick', 'face') if '11,789' not in x][:4], flush=True)
            x, y = w.centre()
            if order == 'old':
                w.click(x, y); print('   face clicked first:', state(w, t+'-1'), '| buttons:', [b for b in w.buttons() if 'Pick' in b])
                if 'Use Pick' in w.buttons(): w.press('Use Pick'); print('   Use Pick ->', w.status())
            else:
                w.press('Use Pick'); print('   Use Pick pressed:', w.status())
                w.click(x+40, y); print('   face clicked:', state(w, t+'-1'), '| buttons:', [b for b in w.buttons() if 'Pick' in b])
                if order == 'new': w.press('Use Pick'); w.settled(); print('   Use Pick again ->', w.status())
                else: w.press('Fit'); w.key('Escape'); print('   second press skipped, Escape ->', w.status())
            d = json.loads(p.read_text()) if False else w.save(); print('   saved pick_names:', [i.get('pick_names') for i in d['items'] if i['name'] == 'Sketch 1'])

def delete_question():
    for after in ('look', 'command', 'undo', 'row', 'recent', 'escape'):
        t = 'dq-'+after; b = fixture(t+'-b', [box(1, 'Elsewhere')]); p = fixture(t, FX())
        with opened(b, t+'-teach', data=t) as w: w.settled()
        with opened(p, t, data=t) as w:
            w.settled(); show(w, 'Fillet 1'); w.key('Escape'); row(w, 'Box 1')
            w.rc('key', 'c=Delete', 'wait=1'); print('DQ', after, 'question:', qtext(w)[:1], question(w), '|', state(w, t+'-q'), flush=True)
            if after == 'look': w.press('Iso')
            elif after == 'command': w.press('Sphere')
            elif after == 'undo': w.press('Undo')
            elif after == 'row': row(w, 'Box 2')
            elif after == 'escape': w.key('Escape')
            elif after == 'recent':
                from part1 import select_recent
                select_recent(w, b); w.until('opened', lambda: b.name in w.title() or 'nsaved' in (w.status() or ''))
                print('   recent ->', w.title(), w.status());
            print('   after', after, ':', state(w, t+'-a'), '| question still:', question(w), flush=True)
            if b.name in w.title(): w.path = b
            if question(w): w.press('Cancel')
            print('   saved:', names_saved(w), flush=True)

def shift_delete():
    for sel in ('heading1', 'heading2', 'row-onerowpart', 'row-fillet', 'heading2+fillet', 'box1', 'sketch'):
        t = 'sd-'+sel.replace('+', '_'); p = fixture(t, FX())
        with opened(p, t) as w:
            w.settled(); show(w, 'Fillet 1'); w.key('Escape')
            if sel == 'heading1': row(w, 'Part 1')
            elif sel == 'heading2': row(w, 'Part 2')
            elif sel == 'row-onerowpart': row(w, 'Box 2')
            elif sel == 'row-fillet': row(w, 'Fillet 1')
            elif sel == 'heading2+fillet': row(w, 'Part 2'); rr(w, 'Fillet 1', shift=True)
            elif sel == 'box1': row(w, 'Box 1')
            elif sel == 'sketch': row(w, 'Sketch 1')
            st = state(w, t)
            said, q, qt = do_delete(w, 'shift', 'cancel'); s1 = names_saved(w)
            said2, q2, qt2 = do_delete(w, 'key', 'cancel'); s2 = names_saved(w)
            print(f'SD {sel}: {st}\n   Shift+Delete -> {said!r} {q} {qt[:1]} saved={s1}\n   Delete -> {said2!r} {q2} {qt2[:1]} saved={s2}', flush=True)

def hole_open():
    t = 'ho'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w)
        w.press('Hole'); w.click(*w.b1); w.settled(); print('HO after a hole:', state(w, t+'-1'), '| Cancel shown:', 'Cancel' in w.buttons(), flush=True)
        said, q, qt = do_delete(w, 'key', 'cancel'); print('   Delete ->', said, q, qt[:1], '| saved:', names_saved(w), flush=True)
        w.press('Undo'); w.press('Hole'); w.click(*w.b1); w.settled(); w.click(*w.b2); w.settled()
        print('   next click (second hole on Box 2):', state(w, t+'-2'), flush=True)
        said, q, qt = do_delete(w, 'shift', 'cancel'); print('   Shift+Delete ->', said, q, qt[:1], '| saved:', names_saved(w), flush=True)

if __name__ == '__main__':
    which = sys.argv[1:] or ['sf', 'pe', 'mm', 'up', 'dq', 'sd', 'ho']
    if 'sf' in which:
        for cmd in ('Linear Pattern', 'Mirror', 'Fillet', 'Union', 'Cut', 'Plane', 'Shell', 'Measure'):
            for end in ('escape', 'return'): wrap(select_first, cmd, end)
    if 'pe' in which:
        for cmd in ('Mirror', 'Linear Pattern', 'Fillet'): wrap(props_edit, cmd)
    if 'mm' in which: wrap(measure_move)
    if 'up' in which: wrap(usepick_words)
    if 'dq' in which: wrap(delete_question)
    if 'sd' in which: wrap(shift_delete)
    if 'ho' in which: wrap(hole_open)
