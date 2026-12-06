"""stepback: per-face surface kind, area and bounds of each solid in a STEP file, from the file alone,
using the repository's independent oracle (crates/engine/tests/step_readback)."""
import sys
from collections import Counter
sys.path.insert(0, '/Users/edwardtan/git/solid-new/.worktrees/v016/crates/engine/tests/step_readback')
import check
from part21 import File
from geometry import Surface

from pathlib import Path
db = File(Path(sys.argv[1]))
for i in db.solids:
    row = db.entities[i]
    name, outer = row['MANIFOLD_SOLID_BREP']
    edges = {}
    uses = Counter()
    faces = db.get(outer, 'CLOSED_SHELL')[1]
    bound = db.get(faces[0], 'ADVANCED_FACE')[1][0]
    first = check.loop_edges(db, bound, edges)[0][0]
    origin = db.vertex(edges[first].a)
    total_v = total_a = 0.
    kinds = Counter()
    for face in faces:
        a, v = check.measure_face(db, face, edges, uses, origin)
        s = Surface(db, db.get(face, 'ADVANCED_FACE')[2])
        kinds[s.kind] += 1
        total_v += v; total_a += a
        print(f'face\t#{face}\t{s.kind}\t{a:.6f}')
    print(f'solid\t{name}\tfaces {len(faces)}\tedges {len(edges)}\tarea {total_a:.6f}\tvolume {total_v:.6f}\t{dict(kinds)}')
