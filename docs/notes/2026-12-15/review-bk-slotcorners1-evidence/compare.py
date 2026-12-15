import sys, json
from pathlib import Path
P = Path(__file__).resolve().parent/'parts'/'trial'
def sk(p): return [it for it in json.loads(Path(p).read_text())['items'] if 'sketch' in it][-1]['sketch']
def pts(s): return {p['id']: p['at'] for p in s['points']}
for name in sys.argv[1:]:
    c, d = P/(name+'-cor'), P/(name+'-dim')
    s0c, s0d = (c/'start.solid').read_bytes(), (d/'start.solid').read_bytes()
    r1, dm, st = sk(c/'r1.solid'), sk(d/'dim.solid'), sk(c/'start.solid')
    a, b = pts(r1), pts(dm)
    diff = max(max(abs(x-y) for x, y in zip(a[k], b[k])) for k in a) if a.keys() == b.keys() else 'IDS DIFFER'
    same = {k: r1.get(k) == st.get(k) for k in st if k not in ('points', 'curves')}
    curves_kind = [list(x.keys()) for x in r1['curves']] == [list(x.keys()) for x in st['curves']]
    # curve refs identical (ids of points per curve) - compare everything but radius values
    def refs(s): return [{k: v for k, v in cv.items() if k not in ('radius',)} for cv in s['curves']]
    r23 = (c/'r1.solid').read_bytes() == (c/'r2.solid').read_bytes() == (c/'r3.solid').read_bytes()
    undo = (c/'undo.solid').read_bytes() == s0c
    radii = [(cv.get('id'), cv.get('radius')) for cv in r1['curves'] if 'radius' in json.dumps(cv)]
    print(name, '| starts equal', s0c == s0d, '| max point diff vs dimension', diff,
          '| unchanged:', ','.join(k for k, v in same.items() if not v) or 'all', '| curve refs same', refs(r1) == refs(st),
          '| r1=r2=r3', r23, '| undo==start', undo)
    print('   points', {k: [round(v, 6) for v in a[k]] for k in sorted(a)})
