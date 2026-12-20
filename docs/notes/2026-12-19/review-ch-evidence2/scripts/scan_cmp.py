import sys, collections
def load(p):
    m = collections.defaultdict(list)
    for line in open(p, errors="replace"):
        line = line.rstrip("\n")
        if not line: continue
        m[line.split("\t", 1)[0]].append(line)
    return m
a, b = load(sys.argv[1]), load(sys.argv[2])
files = sorted(set(a) | set(b))
diff = [f for f in files if sorted(a.get(f, [])) != sorted(b.get(f, []))]
rows = lambda m: sum(1 for f in m for l in m[f] if l.split("\t")[2] not in ("omitted", "none"))
status = lambda m, s: sum(1 for f in m for l in m[f] if len(l.split("\t")) > 3 and l.split("\t")[3] == s)
for name, m in (("A", a), ("B", b)):
    print(f"{name}: files={len(m)} rows={rows(m)} built={status(m,'built')} failed={status(m,'failed')} failed_passed={status(m,'failed_passed')} waiting={status(m,'waiting')} empty={status(m,'empty')} none={sum(1 for f in m for l in m[f] if l.split(chr(9))[2]=='none')}")
print(f"files differing: {len(diff)}")
for f in diff:
    print("FILE", f)
    sa, sb = set(a.get(f, [])), set(b.get(f, []))
    for l in sorted(sa - sb): print("  -", l[:300])
    for l in sorted(sb - sa): print("  +", l[:300])
