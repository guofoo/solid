# Review CP: open each file hidden, watch to rest, select each finish row (and the last row) to read its
# properties, save, and record. Usage: TREE=... look.py <group> <file>...
import sys, json, hashlib
from cp import *
from watch import watch, snapshot
group = sys.argv[1]
for src in sys.argv[2:]:
    name = P(src).name.replace('.solid', '').replace('.json', '')
    with session(group + '-' + name, src) as w:
        seen, rest, t = watch(w, limit=int(os.environ.get('LIMIT', '300')))
        rows = seen[-1][1]['rows']
        reads = {}
        for r in rows:
            base = r.split(' (')[0]
            if any(k in base.lower() for k in ('fillet', 'chamfer', 'shell', 'radii', 'round', 'bevel')) or r == rows[-1]:
                try:
                    w.press(r)
                except Exception as e:
                    reads[r] = 'press failed'
                    continue
                s2, rest2, t2 = watch(w, limit=120, rest=5)
                reads[r] = s2[-1][1]['props'] + ['BAR: ' + s2[-1][1]['bar']]
        b = w.save('saved')
        (w.root / 'final_tree.txt').write_text(w.tree())
        record('look', group, name, 'rest' if rest else 'NOT AT REST', json.dumps(rows), json.dumps(seen[-1][1]['notes']), json.dumps(reads), len(b), hashlib.sha1(b).hexdigest()[:12])
