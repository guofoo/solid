#!/usr/bin/env python3
"""Compare all 15 corpus probes across main (d0ec362f), round 6 (93ae37ab), and Trial S (64f49ef4)."""
import csv, gzip, re
from collections import Counter
from pathlib import Path

TABLES = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/copysolo1/tables")
R6_ITEM2 = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/copysolo1/notes/review-dr-mirrorfuse1-r6-second-read-evidence/item2-trial-r6.tsv.gz")

MAIN_WORDS_PHRASES = (
    "is gone.",
    "has split.",
    "The saved pick needs a replacement.",
    "Press Replace Reference",
    "Pick a flat face",
    "Pick two edges",
    "The hole entry is outside its named face",
    "the drill centre misses its cylindrical face",
    "the drill extends past the end of the cylindrical face",
    "From end is outside the cylindrical face",
    "The radial hole misses the cylinder",
    "does not reach a solid body",
)

def parse_pt(s):
    m = re.search(r"\((-?\d+\.\d+),(-?\d+\.\d+),(-?\d+\.\d+)\)", s)
    if not m:
        return None
    return tuple(float(m.group(i)) for i in (1, 2, 3))

def pt_dist(a, b):
    if a is None or b is None:
        return None
    return max(abs(a[i] - b[i]) for i in range(3))

# 1. dr_item2 (10,560 cells)
def score_item2():
    def load(p):
        op = gzip.open if str(p).endswith(".gz") else open
        with op(p, "rt") as f:
            return {(r["seed"], r["repeat"], r["gap"], r["stock"], r["reader"], r["slot"], r["state"]): r
                    for r in csv.DictReader(f, delimiter="\t")}
    m = load(TABLES / "dr_item2-main.tsv")
    r6 = load(R6_ITEM2)
    s = load(TABLES / "dr_item2-solo.tsv")
    assert set(m) == set(r6) == set(s), (len(m), len(r6), len(s))
    def cls(r):
        if r["status"] == "AT": return "AT"
        if r["status"] == "OFF": return "ELSEWHERE"
        if r["status"] == "FAIL" and any(p in r["info"] for p in MAIN_WORDS_PHRASES): return "MAIN_WORDS"
        return "OTHER"
    print("=== dr_item2 (10,560 cells, live main d0ec362f vs r6 vs Trial S) ===")
    for name, pred in [("separate (7,920)", lambda k: float(k[2]) > 0), ("joined (2,640)", lambda k: float(k[2]) < 0)]:
        print(f"  [{name}]")
        for tn, tbl in [("main", m), ("r6", r6), ("S", s)]:
            c = Counter(cls(tbl[k]) for k in m if pred(k))
            lost = sum(1 for k in m if pred(k) and cls(m[k]) == "AT" and cls(tbl[k]) != "AT")
            print(f"    {tn:4s}: AT={c['AT']:5d}  MAIN_WORDS={c['MAIN_WORDS']:5d}  OTHER={c['OTHER']:4d}  ELSEWHERE={c['ELSEWHERE']:4d}  LOST={lost}")
        # Check if S ever differs from main on ELSEWHERE
        diff_else = [k for k in m if pred(k) and cls(s[k]) == "ELSEWHERE" and s[k]["actual"] != m[k]["actual"]]
        print(f"    S ELSEWHERE differing from main's coord: {len(diff_else)}")

# 2. Line-by-line diff of the 14 fast probes across main, r6, solo
def compare_fast():
    probes = [
        "dr2_item1", "dr2_item4", "dr2_item4b", "dr2_item4c", "dr2_item5_6_7",
        "dr_item3_4", "dr_item3_4b", "dr_item3_4c",
        "dn_item3", "dn_item5", "dn_s1", "dn_cl", "dn_bare", "dn_chain",
    ]
    print("\n=== Fast probes: every row where main, r6, or S differ (beyond 1e-4 mm) ===")
    for p in probes:
        def load_rows(tag):
            rows = {}
            order = []
            for ln in (TABLES / f"{p}-{tag}.tsv").read_text().splitlines():
                if not ln.strip() or ln.startswith("#") or ln.startswith("  "):
                    continue
                parts = ln.split("\t")
                if p.startswith("dn_"):
                    key = (parts[0], parts[1]) if len(parts) > 1 else (parts[0], "")
                    val = "\t".join(parts[2:]) if len(parts) > 2 else ""
                elif p == "dr2_item5_6_7":
                    key = tuple(parts[:5]) if parts[0] == "I5" else (parts[0], parts[1], parts[2] if len(parts) > 2 else "")
                    if parts[0] == "I5":
                        key = tuple(parts[:5])
                        val = "\t".join(parts[5:])
                    elif parts[0] == "I6":
                        key = (parts[0], parts[1])
                        val = "\t".join(parts[2:])
                    elif parts[0].startswith("I7"):
                        key = tuple(parts[:4])
                        val = "\t".join(parts[4:])
                    else:
                        key = (parts[0],)
                        val = "\t".join(parts[1:])
                else:
                    key = (parts[0],)
                    val = "\t".join(parts[1:])
                rows[key] = val
                order.append(key)
            return rows, order
        rm, om = load_rows("main")
        rr, or6 = load_rows("r6")
        rs, os_ = load_rows("solo")
        keys = list(dict.fromkeys(om + or6 + os_))
        diffs = []
        for k in keys:
            vm, vr, vs = rm.get(k, "<MISSING>"), rr.get(k, "<MISSING>"), rs.get(k, "<MISSING>")
            # Normalize -0.000000 -> 0.000000 and tiny <1e-5 diffs
            def norm(v):
                return v.replace("-0.000000", "0.000000")
            if norm(vm) != norm(vr) or norm(vm) != norm(vs) or norm(vr) != norm(vs):
                # Check if all three are OK at same point within 1e-4
                pm, pr, ps = parse_pt(vm), parse_pt(vr), parse_pt(vs)
                if pm and pr and ps and pt_dist(pm, pr) < 1e-4 and pt_dist(pm, ps) < 1e-4:
                    continue
                diffs.append((k, vm, vr, vs))
        print(f"\n--- {p}: {len(keys)} rows, {len(diffs)} rows differ ---")
        for k, vm, vr, vs in diffs:
            print(f"  KEY {k}")
            print(f"    main: {vm[:140]}")
            print(f"    r6  : {vr[:140]}")
            print(f"    S   : {vs[:140]}")

score_item2()
compare_fast()
