from pathlib import Path

BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dk")

def load_tsv(paths):
    rows = {}
    for p in paths:
        if not p.exists():
            continue
        for line in p.read_text().splitlines():
            parts = line.split("\t")
            if len(parts) < 11 or parts[0] == "group" or parts[0].startswith("  "):
                continue
            key = (parts[0], parts[1], parts[2])
            rows[key] = parts
    return rows

branch = load_tsv([BASE / "probe_branch.out"])
main = load_tsv([
    BASE / "probe_main_g3.out",
    BASE / "probe_main_g5.out",
    BASE / "probe_main_g1.out",
    BASE / "probe_main_gextra.out",
    BASE / "probe_main_g4b.out",
    BASE / "probe_main_g6.out",
])

print("=== GROUP 5: 20 ORDINARY SHELLS (branch vs main) ===")
g5_keys = sorted(k for k in branch if k[0] == "g5")
g5_same = 0
g5_diff = 0
for k in g5_keys:
    b = branch[k]
    m = main.get(k)
    if not m:
        print(f"MISSING in main: {k}")
        continue
    same_v = (b[5] == m[5])
    same_a = (b[6] == m[6])
    same_kind = (b[4] == m[4])
    if same_v and same_a and same_kind:
        g5_same += 1
    else:
        g5_diff += 1
        print(f"DIFF {k}: branch=({b[4]},{b[5]},{b[6]}) main=({m[4]},{m[5]},{m[6]})")
print(f"g5 summary: {g5_same} identical (exact to 12dp & kind), {g5_diff} different out of {len(g5_keys)} route-rows ({len(g5_keys)//3} parts)")

print("\n=== GROUP 3, EXTRA, 4, 6, 1: BRANCH vs MAIN COMPARISON ===")
for grp_prefix in ("3a", "3b", "3c", "3d", "4a", "4b", "6a", "6b", "6c", "6d", "6e", "6f", "6g", "6h", "g1"):
    keys = sorted(k for k in branch if k[0].startswith(grp_prefix))
    for k in keys:
        if k[2] != "new" and k[2] != "mesh":
            continue
        b = branch[k]
        m = main.get(k)
        m_str = f"{m[3]}({m[4]}) v={m[5]} dv={m[9]} da={m[10]}" if m else "MISSING"
        b_str = f"{b[3]}({b[4]}) v={b[5]} dv={b[9]} da={b[10]}"
        same = (m is not None and b[3] == m[3] and b[5] == m[5] and b[6] == m[6])
        if b[3] != "OK" or (m is not None and m[3] != "OK") or not same:
            print(f"{k[0]}\t{k[1]}\t{k[2]}\tsame={same}\tB:[{b_str}]\tM:[{m_str}]")
