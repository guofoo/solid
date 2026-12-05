import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
def enter(w, idx, text):
    node = w.rc('ui', 'find', 'role=text_field', f'nth={idx}')
    m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
    w.rc('ui', 'type', f'node={m[1]}', f't={text}', 'from=0', f'to={len(m[2] or "")}'); w.key('ReturnKey')
# An Intersect's operand back under a taken name: a file whose separate part is headed "Sphere 1" (a heading),
# and a file with a loose row of that name written by hand (older file).
path = WORK/'intersect2.solid'
write_doc(path, [box(1, 'Box 1'), item(2, 'Sphere 1', shape=dict(type='sphere', radius=14.0), position=[0., 10., 0.]),
                 item(3, 'Intersect 1', combine=dict(mode='intersect', inputs=[1, 2])),
                 item(4, 'Peg', shape=dict(type='cylinder', radius=3.0, height=10.0), position=[60., 5., 0.])])
with opened(path, 'intersect2') as w:
    w.settled(); w.press('Part 2'); print('heading fields', re.findall(r'text_field ="([^"]*)"', w.ui())[:2])
    enter(w, 0, 'Sphere 1'); print('rename heading ->', w.status(), [b for b in w.buttons() if re.match(r'(Part|Sphere|Peg|Box|Intersect)', b)])
    w.pressp('Intersect 1'); w.press('Delete'); w.settled(); print('Delete ->', w.status(), [b for b in w.buttons() if re.match(r'(Part|Sphere|Peg|Box|Intersect)', b)])
    d = w.save(); print('INTERSECT2 saved', [(i['name'], i.get('heading')) for i in d['items']], json.dumps(d.get('headings', ''))[:200], flush=True)
    w.press('Undo'); w.settled(); print('Undo ->', w.status(), [b for b in w.buttons() if re.match(r'(Part|Sphere|Peg|Box|Intersect)', b)])
    w.press('Redo'); w.settled(); print('Redo ->', w.status(), [b for b in w.buttons() if re.match(r'(Part|Sphere|Peg|Box|Intersect)', b)])
    d = w.save(); print('INTERSECT2 after redo', [i['name'] for i in d['items']], flush=True)
