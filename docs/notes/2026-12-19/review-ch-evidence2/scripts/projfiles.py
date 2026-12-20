import json, sys
root, lst = sys.argv[1], sys.argv[2]
hits = []
for rel in open(lst).read().split():
    try:
        d = json.load(open(f"{root}/{rel}"))
    except Exception as e:
        print("ERR", rel, e); continue
    def walk(o):
        if isinstance(o, dict):
            for k, v in o.items():
                if k == "part_curves" and isinstance(v, list):
                    for r in v:
                        if isinstance(r, list) and len(r) == 3 and r[2] is not None:
                            yield True
                yield from walk(v)
        elif isinstance(o, list):
            for v in o: yield from walk(v)
    if any(walk(d)): hits.append(rel)
print(len(hits))
for h in hits: print(h)
