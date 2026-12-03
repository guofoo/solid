import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p8-rot.solid')
def centre(t):
    m = re.search(r'centre \(([-0-9.]+), ([-0-9.]+), ([-0-9.]+)\)', t); return tuple(map(float, m.groups())) if m else None
def size(t):
    m = re.search(r'"([0-9.]+ x [0-9.]+ x [0-9.]+) mm, volume ([^"]*)"', t); return m.groups() if m else None
def rot_fields(w):
    t = w.ui(); lines = t.splitlines()
    i = next(k for k, l in enumerate(lines) if 'Rotation (degrees)' in l)
    ids = [re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', l) for l in lines[i:] if 'text_field' in l][:3]
    return [(m[1], m[2]) for m in ids]
def set_rot(w, k, value):
    node, old = rot_fields(w)[k]
    w.rc('ui', 'type', f'node={node}', f't={value}', 'from=0', f'to={len(old or "")}')
    w.key('ReturnKey')
with opened(p) as w:
    w.idle(); w.press('Part 1'); w.idle(); t = w.ui()
    print('start', rot_fields(w), size(t), centre(t))
    for k, v, label in [(1, '90', 'Y=90'), (1, '180', 'Y=180'), (1, '270', 'Y=270'), (0, '90', 'X=90,Y=270'), (2, '33.5', 'Z=33.5')]:
        set_rot(w, k, v); w.idle(); t = w.ui()
        print(label, rot_fields(w), size(t), centre(t), st(t))
    d = w.save(); print('saved rotation', [i.get('rotation') for i in d['items']], [i.get('part') for i in d['items']][:1])
with opened(p, 'p8-reopen') as w:
    w.idle(); w.press('Part 1'); w.idle(); t = w.ui()
    print('reopen', rot_fields(w), size(t), centre(t))
