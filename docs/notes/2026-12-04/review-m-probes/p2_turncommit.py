import sys, json, re, shutil, math
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
def fields(w): return re.findall(r'text_field(?: ="([^"]*)")?', w.ui())
def enter(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
which = sys.argv[1:] or ['turn', 'intersect']
if 'turn' in which:
    path = WORK/'turncommit.solid'; shutil.copy(ROOT/'demos/fixtures/v034-sheave.solid', path)
    with opened(path, 'turncommit') as w:
        w.settled(); w.press('Sketch 2'); w.press('Revolve Cut'); w.menu('Horizontal axis'); w.settled()
        print('cut', w.status()); w.pressp('Cut 1'); print('vol', w.exact())
        ids0 = [i.get('sketch', {}).get('next_ids') for i in w.save()['items']]
        print('next_ids after cut', ids0)
        w.pressp('Cut 1'); w.press('Delete'); print('Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete ') or b == 'Cancel'])
        if 'Cancel' in w.buttons():
            b = [b for b in w.buttons() if re.match(r'Delete \d', b)]; w.press(b[0]) if b else None
        w.settled(); print('deleted ->', w.status(), [b for b in w.buttons() if re.match(r'(Sketch|Revolve|Cut) \d', b)])
        w.press('Undo'); w.settled(); print('Undo ->', w.status(), [b for b in w.buttons() if re.match(r'(Sketch|Revolve|Cut) \d', b)])
        w.pressp('Sketch 2'); w.press('Edit Sketch'); w.expect('Finish Sketch')
        # Add a point: the Point tool, then a click inside the view.
        w.press('Point'); x, y = w.centre(); w.click(x + 200, y + 150); print('point ->', w.status())
        w.press('Line'); w.click(x + 200, y + 200); w.click(x + 260, y + 200); w.key('Escape'); print('line ->', w.status())
        w.press('Circle'); w.click(x - 250, y + 200); w.click(x - 230, y + 200); w.key('Escape'); print('circle ->', w.status())
        w.press('Finish Sketch'); w.settled(); print('finish ->', w.status())
        d = w.save(); print('TURN saved', [i['name'] for i in d['items']], [i.get('sketch', {}).get('next_ids') for i in d['items']], flush=True)
        sk = next(i for i in d['items'] if i['name'] == 'Sketch 2')['sketch']
        ids = [p['id'] for p in sk['points']]; print('Sketch 2 point ids', ids, 'dupes', len(ids) != len(set(ids)))
if 'intersect' in which:
    path = WORK/'intersect-name.solid'
    write_doc(path, [box(1, 'Box 1'), item(2, 'Sphere 1', shape=dict(type='sphere', radius=14.0), position=[0., 10., 0.]),
                     item(3, 'Intersect 1', combine=dict(mode='intersect', inputs=[1, 2])),
                     item(4, 'Peg', shape=dict(type='cylinder', radius=3.0, height=10.0), position=[60., 5., 0.])])
    with opened(path, 'intersect-name') as w:
        w.settled(); w.press('Peg'); enter(w, 0, 'Sphere 1'); print('rename Peg to Sphere 1 ->', w.status(), fields(w)[:1])
        names = [b for b in w.buttons() if re.match(r'(Box|Sphere|Intersect|Peg|Part)', b)]; print('tree', names)
        w.pressp('Intersect 1'); w.press('Delete'); print('Delete ->', w.status(), [b for b in w.buttons() if b.startswith('Delete ') or b == 'Cancel'])
        w.settled(); print('tree after', [b for b in w.buttons() if re.match(r'(Box|Sphere|Intersect|Peg|Part)', b)])
        d = w.save(); print('INTERSECT saved', [i['name'] for i in d['items']])
        w.press('Undo'); w.settled(); print('Undo ->', w.status(), [b for b in w.buttons() if re.match(r'(Box|Sphere|Intersect|Peg|Part)', b)])
        d = w.save(); print('INTERSECT after undo', [i['name'] for i in d['items']], flush=True)
