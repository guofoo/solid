import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
def fields(w): return re.findall(r'text_field(?: ="([^"]*)")?', w.ui())
def typ(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}')
    return m[1]
which = sys.argv[1:] or ['box', 'extrude']
if 'box' in which:
    for tool in ['Plane', 'Hole', 'Fillet-cmdfirst']:
        path = WORK/f'draft-box-{tool}.solid'; write_doc(path, [box(1, 'Box 1'), box(2, 'Box 2', at=(60., 10., 0.))])
        with opened(path, f'draft-box-{tool}') as w:
            w.press('Top'); w.press('Box 1'); i = fields(w).index('40')
            node = typ(w, i, '55'); print(tool, 'typed, fields', fields(w)[:5], w.status())
            if tool == 'Fillet-cmdfirst':
                x, y, ww, hh = w.canvas(); w.press('Fillet')
            else:
                w.press(tool)
            print(tool, 'tool open', w.status(), 'fields', fields(w)[:5])
            w.key('Escape'); print(tool, 'escaped', w.status(), 'fields', fields(w)[:5])
            # Is the typed value there? press Return in that field
            f = fields(w)
            if '55' in f:
                w.rc('ui', 'act', f'node={node}', 'press', 'wait=1') if False else None
                w.key('ReturnKey'); print(tool, 'Return ->', w.status())
            w.settled()
            d = w.save(); print('DRAFT', tool, 'saved widths', [(i['name'], i['shape']['width']) for i in d['items']], flush=True)
if 'extrude' in which:
    path = WORK/'draft-extrude.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/clamp-built.solid', path)
    with opened(path, 'draft-extrude') as w:
        w.settled(); w.pressp('Extrude 1')
        print('fields', fields(w)); print('buttons', [b for b in w.buttons() if b not in ('New',)][-30:])
if 'endundo' in which:
    for row in ['Extrude 1', 'Extrude 3']:
        path = WORK/f'draft-end-{row[-1]}.solid'; shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/clamp-built.solid', path)
        with opened(path, f'draft-end-{row[-1]}') as w:
            w.settled(); w.pressp(row); print(row, 'fields', fields(w)[:5])
            hi = 1
            typ(w, hi, '41'); print(row, 'typed 41', fields(w)[:5])
            w.press('Choose end')
            items = re.findall(r'menu_item "([^"]*)"', w.ui()); print(row, 'end menu', items)
            other = [x for x in items if x not in ('Blind',)]
            w.menu(other[0]); w.settled(); print(row, 'chose', other[0], '->', w.status(), fields(w)[:5])
            w.press('Undo'); w.settled(); print(row, 'Undo ->', w.status(), fields(w)[:5])
            w.press('Undo'); w.settled(); print(row, 'Undo 2 ->', w.status(), fields(w)[:5])
            w.press('Redo'); w.settled(); print(row, 'Redo ->', w.status(), fields(w)[:5])
            d = w.save(); e = next(i for i in d['items'] if i['name'] == row)
            print('ENDUNDO', row, json.dumps(e.get('extrude')), [json.dumps(i.get('combine')) for i in d['items'] if i.get('combine')], flush=True)
