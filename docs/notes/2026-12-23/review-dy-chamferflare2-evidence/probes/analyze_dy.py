import csv, math, os

BASE = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dy/tables"

def read_tsv(name):
    with open(os.path.join(BASE, name), newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))

# 1. Item 3 & 5: Grid comparison (630 rows: 522 grid + 108 stress)
gt = read_tsv("item3-grid-trial.tsv")
gb = read_tsv("item3-grid-base.tsv")
assert len(gt) == len(gb) == 630

def stats(rows, group):
    sub = [r for r in rows if r["group"] == group]
    ex = sum(1 for r in sub if r["exact"] == "true")
    ref = sum(1 for r in sub if r["route"] == "refused")
    tri = [r for r in sub if r["exact"] == "false" and r["route"] != "refused"]
    ex_rows = [r for r in sub if r["exact"] == "true"]
    tri_rv = sum(1 for r in tri if r["right_v"] == "true")
    tri_ra = sum(1 for r in tri if r["right_a"] == "true")
    tri_out_v = [r for r in tri if r["inside_v"] == "false"]
    tri_out_a = [r for r in tri if r["inside_a"] == "false"]
    ex_out_v = [r for r in ex_rows if r["inside_v"] == "false"]
    ex_out_a = [r for r in ex_rows if r["inside_a"] == "false"]
    return {
        "n": len(sub), "exact": ex, "refused": ref, "tri": len(tri),
        "tri_rv": tri_rv, "tri_ra": tri_ra,
        "tri_out_v": len(tri_out_v), "tri_out_a": len(tri_out_a),
        "ex_out_v": [r["id"] for r in ex_out_v],
        "ex_out_a": [r["id"] for r in ex_out_a],
        "tri_out_v_ids": [r["id"] for r in tri_out_v],
        "tri_out_a_ids": [r["id"] for r in tri_out_a],
    }

print("=== ITEM 3 SUMMARY ===")
for grp in ["grid", "stress"]:
    print(f"BASE  {grp}:", stats(gb, grp))
    print(f"TRIAL {grp}:", stats(gt, grp))

# Check for any regression: right/inside on base and wrong/refused on trial
reg_v = []
reg_a = []
reg_exact = []
reg_refused = []
newly_right_v = 0
newly_right_a = 0
for rb, rt in zip(gb, gt):
    assert rb["id"] == rt["id"]
    if rb["exact"] == "true" and rt["exact"] != "true":
        reg_exact.append((rb["id"], rb["route"], rt["route"]))
    if rb["route"] != "refused" and rt["route"] == "refused":
        reg_refused.append((rb["id"], rb["route"], rb["written_v"], rt["sentence"]))
    if rb["inside_v"] == "true" and rt["inside_v"] == "false":
        reg_v.append((rb["id"], rb["route"], rt["route"], rb["raw_v"], rt["raw_v"], rb["hand_v"]))
    if rb["inside_a"] == "true" and rt["inside_a"] == "false":
        reg_a.append((rb["id"], rb["route"], rt["route"], rb["raw_a"], rt["raw_a"], rb["hand_a"]))
    if rb["group"] == "grid":
        if rb["right_v"] == "false" and rt["right_v"] == "true":
            newly_right_v += 1
        if rb["right_a"] == "false" and rt["right_a"] == "true":
            newly_right_a += 1

print(f"Regressions: exact_lost={len(reg_exact)}, new_refused={len(reg_refused)}, inside_v_lost={len(reg_v)}, inside_a_lost={len(reg_a)}")
if reg_exact: print("  exact_lost:", reg_exact)
if reg_refused: print("  new_refused:", reg_refused)
if reg_v: print("  inside_v_lost:", reg_v)
if reg_a: print("  inside_a_lost:", reg_a)
print(f"Grid newly right (within 0.0005): V={newly_right_v}, A={newly_right_a}")

# Check exact_misses (3 rows) on base and trial
miss_ids = ["C-none-L10-a45-b45-h12-s8", "C-none-L12-a0-b-15-h12-s4", "F-cyl-5-s8"]
print("\n=== ITEM 3 EXACT MISSES (BASE vs TRIAL) ===")
by_b = {r["id"]: r for r in gb}
by_t = {r["id"]: r for r in gt}
for mid in miss_ids:
    rb, rt = by_b[mid], by_t[mid]
    print(f"{mid}:")
    print(f"  BASE : exact={rb['exact']} V={rb['raw_v']}±{rb['err_v']} (w={rb['written_v']}, hand={rb['hand_v']}, in={rb['inside_v']}) A={rb['raw_a']}±{rb['err_a']} (w={rb['written_a']}, hand={rb['hand_a']}, in={rb['inside_a']})")
    print(f"  TRIAL: exact={rt['exact']} V={rt['raw_v']}±{rt['err_v']} (w={rt['written_v']}, hand={rt['hand_v']}, in={rt['inside_v']}) A={rt['raw_a']}±{rt['err_a']} (w={rt['written_a']}, hand={rt['hand_a']}, in={rt['inside_a']})")

# Build Item 3 sample of 40 diverse rows
sample_ids = []
want_prefixes = [
    # Straight (a0-b0), mild flare, 45° flare, steep flare (60, 80), negative flare (-5, -15, -10)
    "C-none-L2-a0-b0-h12-s4", "F-none-L2-a0-b0-h12-s4",
    "C-small-L2-a0-b0-h12-s4", "F-small-L2-a0-b0-h12-s4",
    "C-none-L2-a45-b45-h12-s4", "F-none-L2-a45-b45-h12-s4",
    "C-hole-L2-a45-b45-h12-s4", "F-hole-L2-a45-b45-h12-s4",
    "C-after-L2-a45-b45-h12-s4", "F-after-L2-a45-b45-h12-s4",
    "C-none-L0.5-a45-b45-h12-s2", "F-none-L0.5-a45-b45-h12-s2",
    "C-hole-L0.5-a45-b45-h12-s4", "F-hole-L0.5-a45-b45-h12-s4",
    "C-none-L1-a45-b45-h12-s8", "F-none-L1-a45-b45-h12-s8",
    "C-hole-L2-a45-b45-h12-s6", "F-hole-L2-a45-b45-h12-s6",
    "C-none-L2-a60-b60-h12-s4", "F-none-L2-a60-b60-h12-s4",
    "C-hole-L2-a80-b80-h12-s4", "F-hole-L2-a80-b80-h12-s4",
    "C-none-L2-a45-b0-h12-s4", "F-none-L2-a45-b0-h12-s4",
    "C-none-L2-a45-b-5-h12-s4", "F-none-L2-a45-b-5-h12-s4",
    "C-none-L12-a-10-b-10-h12-s4", "F-none-L12-a-10-b-10-h12-s4",
    "C-mini-L0.5-a45-b45-h3-s2", "F-mini-L0.5-a45-b45-h3-s2",
    "C-miniHole-L0.5-a45-b45-h3-s2.9", "F-miniHole-L0.5-a45-b45-h3-s2.9",
    "C-cut-L2-a45-b45-h12-s4", "F-cut-L2-a45-b45-h12-s4",
    "C-support-L2-a0-b45-h12-s4", "F-support-L2-a0-b45-h12-s4",
    "C-draft-L2-a45-b45-h12-s4", "F-draft-L2-a45-b45-h12-s4",
    "C-shell-L2-a45-b45-h12-s4", "F-arcHole-L2-a0-b45-h12-s4",
]
assert len(want_prefixes) == 40
with open(os.path.join(BASE, "item3-sample40.tsv"), "w", newline="") as f:
    w = csv.writer(f, delimiter="\t")
    w.writerow(["id", "base_route", "trial_route", "hand_v", "base_v", "base_in_v", "trial_v", "trial_err_v", "trial_in_v", "hand_a", "trial_a", "trial_err_a", "trial_in_a"])
    for sid in want_prefixes:
        rb, rt = by_b[sid], by_t[sid]
        w.writerow([sid, rb["route"], rt["route"], rt["hand_v"], rb["raw_v"], rb["inside_v"], rt["raw_v"], rt["err_v"], rt["inside_v"], rt["hand_a"], rt["raw_a"], rt["err_a"], rt["inside_a"]])
print(f"Wrote item3-sample40.tsv (40 rows): trial inside_v={sum(1 for s in want_prefixes if by_t[s]['inside_v']=='true')}/40, base inside_v={sum(1 for s in want_prefixes if by_b[s]['inside_v']=='true')}/40")

# 2. Item 5: The 24 width rows (h == s in [2, 4, 4.001, 4.1, 6, 8], none & hole, C & F)
print("\n=== ITEM 5: 24 WIDTH EQUALITY ROWS ===")
width_rows = []
for op in ["C", "F"]:
    for st in ["none", "hole"]:
        for h in ["2", "4", "4.001", "4.1", "6", "8"]:
            wid = f"{op}-{st}-L2-a45-b45-h{h}-s{h}"
            rb, rt = by_b[wid], by_t[wid]
            width_rows.append((wid, rb, rt))
assert len(width_rows) == 24
with open(os.path.join(BASE, "item5-width24.tsv"), "w", newline="") as f:
    w = csv.writer(f, delimiter="\t")
    w.writerow(["id", "base_route", "base_v", "base_err_v", "trial_route", "trial_v", "trial_err_v", "trial_w_v", "hand_v", "trial_in_v", "trial_a", "trial_err_a", "trial_w_a", "hand_a", "trial_in_a", "trial_sentence"])
    for wid, rb, rt in width_rows:
        w.writerow([wid, rb["route"], rb["raw_v"], rb["err_v"], rt["route"], rt["raw_v"], rt["err_v"], rt["written_v"], rt["hand_v"], rt["inside_v"], rt["raw_a"], rt["err_a"], rt["written_a"], rt["hand_a"], rt["inside_a"], rt["sentence"]])
        if rt["route"] != "refused" or rb["route"] != rt["route"] or rb["sentence"] != rt["sentence"]:
            print(f"  {wid}: base=({rb['route']}, V={rb['raw_v']}±{rb['err_v']}) -> trial=({rt['route']}, V={rt['raw_v']}±{rt['err_v']} w={rt['written_v']} hand={rt['hand_v']} inV={rt['inside_v']} inA={rt['inside_a']})")
refused_16 = [wid for wid, rb, rt in width_rows if rt["route"] == "refused"]
print(f"Width rows: {len(width_rows)} total, {len(refused_16)} refused on trial, {sum(1 for _,rb,rt in width_rows if rb['route']=='refused')} refused on base")
for wid, rb, rt in width_rows:
    if rt["route"] == "refused":
        same = (rb["route"] == "refused" and rb["sentence"] == rt["sentence"])
        if not same:
            print(f"  REFUSAL DIFF {wid}: base=({rb['route']},{rb['sentence']}) trial=({rt['route']},{rt['sentence']})")

# 3. Item 9: 894 tracked roots comparison
rt_roots = read_tsv("item9-roots-trial.tsv")
rb_roots = read_tsv("item9-roots-base.tsv")
map_b = {r["id"]: r for r in rb_roots}
map_t = {r["id"]: r for r in rt_roots}
common_ids = sorted(set(map_b.keys()) & set(map_t.keys()))
only_t = sorted(set(map_t.keys()) - set(map_b.keys()))
only_b = sorted(set(map_b.keys()) - set(map_t.keys()))
diffs = []
for cid in common_ids:
    rb, rt = map_b[cid], map_t[cid]
    # compare route, written_v, err_v, written_a, err_a, sentence
    if (rb["route"], rb["written_v"], rb["err_v"], rb["written_a"], rb["err_a"], rb["sentence"]) != \
       (rt["route"], rt["written_v"], rt["err_v"], rt["written_a"], rt["err_a"], rt["sentence"]):
        diffs.append((cid, rb, rt))
print(f"\n=== ITEM 9: TRACKED ROOTS ===")
print(f"Base roots={len(rb_roots)}, Trial roots={len(rt_roots)}, common={len(common_ids)}, only_base={len(only_b)}, only_trial={len(only_t)}, diffs={len(diffs)}")
for cid, rb, rt in diffs[:20]:
    print(f"  DIFF {cid}: base=({rb['route']} wV={rb['written_v']} eV={rb['err_v']} s={rb['sentence']}) -> trial=({rt['route']} wV={rt['written_v']} eV={rt['err_v']} s={rt['sentence']})")

# 4. Item 12: Cost comparison
cb = read_tsv("item12-cost-base.tsv")
ct = read_tsv("item12-cost-trial.tsv")
print("\n=== ITEM 12: COST COMPARISON (median CPU s) ===")
tot_b = 0.0
tot_t = 0.0
with open(os.path.join(BASE, "item12-compare.tsv"), "w", newline="") as f:
    w = csv.writer(f, delimiter="\t")
    w.writerow(["id", "base_route", "trial_route", "base_med_cpu_s", "trial_med_cpu_s", "ratio", "base_mean_cpu_s", "trial_mean_cpu_s"])
    for rb, rt in zip(cb, ct):
        mb, mt = float(rb["median_cpu_s"]), float(rt["median_cpu_s"])
        tot_b += mb
        tot_t += mt
        w.writerow([rb["id"], rb["route"], rt["route"], f"{mb:.6f}", f"{mt:.6f}", f"{mt/mb:.3f}", rb["mean_cpu_s"], rt["mean_cpu_s"]])
        print(f"  {rb['id']:28s} {rb['route']:5s}->{rt['route']:5s}  base={mb*1000:6.2f}ms  trial={mt*1000:6.2f}ms  ratio={mt/mb:.2f}x")
print(f"  TOTAL median sum: base={tot_b*1000:.2f}ms, trial={tot_t*1000:.2f}ms, ratio={tot_t/tot_b:.3f}x")
