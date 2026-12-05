import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
which = sys.argv[1:] or ['usepick', 'loftsweep', 'recent']

if 'usepick' in which:
    # Case 3: a sketch selected, Use Pick, click a face, press Plane: no Plane on that face.
    path = WORK/'usepick.solid'
    shutil.copy(ROOT/'docs/notes/2026-12-03/review-l-probes/win/face-line.solid', path)
    with opened(path, 'usepick') as w:
        w.press('Top')
        w.press('Sketch 1')
        print('buttons with Pick', [b for b in w.buttons() if 'Pick' in b or 'Reference' in b])
        w.press('Use Pick')
        print('usepick after press', w.texts('pick', 'face', 'click'))
        x, y = w.centre(); w.click(x, y)
        print('usepick after click', w.texts('pick', 'face', 'click', 'plane'))
        w.press('Plane')
        print('usepick after Plane', w.texts('plane', 'face', 'pick'))
        w.key('Escape')
        d = w.save(); print('CASE3 saved', [i['name'] for i in d['items']], flush=True)

if 'loftsweep' in which:
    for row in ['Loft 1', 'Sweep 1']:
        tag = 'del-' + row.split()[0].lower()
        path = WORK/(tag+'.solid'); shutil.copy(ROOT/'samples/handle-and-funnel.solid', path)
        with opened(path, tag) as w:
            w.press(row)
            w.press('Delete')
            t = w.texts('delet', 'goes', '?')
            print(tag, 'after delete', t)
            if any('?' in l for l in t) or 'Delete' in str([b for b in w.buttons() if b.startswith('Delete ')]):
                print(tag, 'question buttons', [b for b in w.buttons() if 'Delete' in b or 'Cancel' in b])
            d = w.save(); print('CASE4', row, 'status', t, 'saved', [i['name'] for i in d['items']], flush=True)

if 'recent' in which:
    # Case 5: open another file from the recent list while a tool waits for a pick; Delete in the new document.
    a = WORK/'recent-a.solid'; b = WORK/'recent-b.solid'
    write_doc(a, [box(1, 'Box 1'), box(2, 'Box 2', at=(60., 10., 0.))])
    write_doc(b, [box(1, 'Box 1', w=10., h=10., d=10., at=(0., 5., 0.)), item(2, 'Sphere 1', shape=dict(type='sphere', radius=5.), position=[30., 5., 0.]), box(3, 'Box 2', w=10., h=10., d=10., at=(90., 5., 0.))])
    for tool in ['Plane', 'Fillet', 'Hole', 'Revolve Cut']:
        tag = 'recent-' + tool.replace(' ', '')
        bb = WORK/(tag+'-b.solid'); shutil.copy(b, bb)
        aa = WORK/(tag+'-a.solid'); shutil.copy(a, aa)
        with opened(bb, tag) as w:  # teach this data folder the recent file
            pass
        with opened(aa, tag) as w:
            w.press('Box 2')
            w.press('Top')
            w.press(tool)
            if tool == 'Plane':
                x, y = w.centre(); w.click(x, y, shift=True)
            print(tag, 'tool waits', w.texts('pick', 'select', 'click', 'face', 'edge'))
            w.press('Recent')
            t = w.until('recent entry', lambda: (lambda t: t if bb.name in t else None)(w.ui()))
            m = re.search(r'#([0-9a-f]+) (?:button|menu_item) "([^"]*' + re.escape(bb.name) + r'[^"]*)"', t)
            print(tag, 'entry', m and m[2])
            w.rc('ui', 'act', f'node={m[1]}', 'press', 'wait=1')
            w.until('b opened', lambda: bb.name in w.title())
            w.path = bb
            print(tag, 'opened', w.texts('select', 'pick', 'open'))
            w.press('Delete')
            print(tag, 'after delete', w.texts('delet'))
            d = w.save(); print('CASE5', tool, 'b keeps', [i['name'] for i in d['items']], flush=True)
