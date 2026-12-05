import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
which = sys.argv[1:] or ['undo', 'exits', 'delfillet']

def doc(path, two=False):
    items = [box(1, 'Box 1'), item(2, 'Fillet 1', fillet=dict(source=1, radius=2.0, edges=[[20.0, 20.0, 0.0]]))]
    if two: items.append(item(3, 'Fillet 2', fillet=dict(source=2, radius=3.0, edges=[[-20.0, 20.0, 0.0]])))
    write_doc(path, items)

def enter(w, idx, text, ret=True):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}')
    if ret: w.key('ReturnKey')
def fields(w): return re.findall(r'text_field(?: ="([^"]*)")?', w.ui())

if 'undo' in which:
    # Edges open, the part changed upstream by Undo while it is open, click, Finish.
    path = WORK/'edges-undo.solid'; doc(path)
    with opened(path, 'edges-undo') as w:
        w.press('Iso')
        w.press('Box 1'); print('box fields', fields(w))
        i = fields(w).index('40'); enter(w, i, '60'); w.settled()
        print('widened', w.status())
        w.pressp('Fillet 1'); print('fillet', w.exact())
        w.press('Edges'); print('edges open', w.status())
        w.press('Undo'); print('undo while Edges open ->', w.status(), '| Edges still open:', 'Cancel Edges' in w.buttons())
        x, y = w.centre(); w.click(x, y); print('click ->', w.status())
        if 'Finish' in w.buttons():
            w.press('Finish'); print('finish ->', w.status())
        w.settled()
        d = w.save(); print('UNDO saved', [(i['name'], i.get('shape', {}).get('width'), i.get('fillet', {}).get('edges')) for i in d['items']], flush=True)

if 'exits' in which:
    for how in ['escape', 'cancel', 'select', 'undo', 'delete', 'other']:
        path = WORK/f'edges-exit-{how}.solid'; doc(path)
        with opened(path, f'edges-exit-{how}') as w:
            w.press('Iso')
            w.press('Box 1'); i = fields(w).index('40')
            w.pressp('Fillet 1'); w.exact()
            w.press('Box 1'); enter(w, i, '50')
            w.pressp('Fillet 1'); w.press('Edges')
            st = w.status(); print(how, 'entered:', st, flush=True)
            # Click an edge while it may be checking: the top-front edge.
            x, y = w.centre(); w.click(x, y - 40); print(how, 'click ->', w.status())
            if how == 'escape': w.key('Escape')
            elif how == 'cancel': w.press('Cancel Edges')
            elif how == 'select': w.press('Select')
            elif how == 'undo': w.press('Undo')
            elif how == 'other': w.press('Chamfer')
            print(how, 'left ->', w.status(), '| visit open:', 'Cancel Edges' in w.buttons())
            if how == 'other': w.key('Escape')
            w.press('Delete'); print(how, 'delete ->', w.status())
            for b in w.buttons():
                if b.startswith('Cancel') and b != 'Cancel Edges': pass
            if 'Cancel' in w.buttons(): w.press('Cancel'); print(how, 'question cancelled')
            w.settled()
            d = w.save(); print('EXIT', how, 'saved', [(i['name'], i.get('shape', {}).get('width'), i.get('fillet', {}).get('edges')) for i in d['items']], flush=True)

if 'delfillet' in which:
    # Delete Fillet 1 with Edges open on Fillet 2 of the same part.
    path = WORK/'edges-delfillet.solid'; doc(path, two=True)
    with opened(path, 'edges-delfillet') as w:
        w.press('Iso'); w.pressp('Fillet 2'); print('fillet2', w.exact())
        w.press('Edges'); w.until('edges ready', lambda: 'Click an edge' in (w.status() or ''))
        w.pressp('Fillet 1'); print('pressed Fillet 1 row in Edges ->', w.status(), '| visit open:', 'Cancel Edges' in w.buttons())
        w.press('Delete'); print('delete ->', w.status(), [b for b in w.buttons() if 'Delete' in b])
        w.settled(); print('after ->', w.status())
        w.pressp('Fillet 2'); print('fillet2 now', w.exact(), w.texts('lost', 'fail'))
        d = w.save(); print('DELFILLET saved', [(i['name'], i.get('fillet')) for i in d['items']], flush=True)
