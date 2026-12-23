from pathlib import Path

DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df")

def load(path: Path):
    rows = {}
    for ln in path.read_text().splitlines()[1:]:
        parts = ln.split("\t")
        key = (parts[0], parts[1])
        rows[key] = parts[2:]
    return rows

t = load(DIR / "item10_trial.tsv")
b = load(DIR / "item10_base.tsv")
keys = sorted(set(t) | set(b))
same = 0
diff = []
for k in keys:
    tv = t.get(k)
    bv = b.get(k)
    if tv == bv:
        same += 1
    else:
        diff.append((k, tv, bv))
print(f"TOTAL_ROOTS={len(keys)} IDENTICAL={same} MOVED={len(diff)}")
for k, tv, bv in diff:
    print(f"MOVED {k[0]} root={k[1]}")
    print(f"  TRIAL: {tv}")
    print(f"  BASE:  {bv}")
