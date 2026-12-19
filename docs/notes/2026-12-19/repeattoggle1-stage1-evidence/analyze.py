import csv
from collections import Counter
from pathlib import Path

R = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1")

def load(name):
    with (R / name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

print("=== 2b. Check ALL non-PlaneDirect mismatches in toggle_rule.tsv ===")
tr = load("toggle_rule.tsv")
non_pd = []
pd_m = 0
for r in tr:
    if r["delta_ok"] == "true":
        if r["delta_doc_eq_fresh"] != "true" or r["delta_vol_ok"] != "true" or r["delta_place_ok"] != "true":
            non_pd.append(("non_eng", r))
        elif r["delta_name_eq_eng"] != "true":
            if r["later_row"] == "PlaneDirect":
                pd_m += 1
            else:
                non_pd.append(("eng_non_pd", r))
    if r["final_keep"] == "true" and r["delta_ok"] != "true":
        non_pd.append(("fail_keep_true", r))
print(f"PlaneDirect-only fresh_wmesh comparison diffs: {pd_m}")
print(f"ALL OTHER delta diffs across {len(tr)} rows: {len(non_pd)}")
for tag, r in non_pd[:20]:
    print(" ", tag, r["toggle"], r["stock"], r["target_kind"], r["later_row"], r["repeat"], r["delta_err"])

print("\n=== 2c. Compare StrictRe vs DeltaRe by toggle ===")
for t in sorted({r["toggle"] for r in tr}):
    sub = [r for r in tr if r["toggle"] == t]
    n = len(sub)
    bb = sum(r["built_before"] == "true" for r in sub)
    sok = sum(r["strict_ok"] == "true" for r in sub)
    sfresh = sum(r["strict_doc_eq_fresh"] == "true" for r in sub)
    dok = sum(r["delta_ok"] == "true" for r in sub)
    dfresh = sum(r["delta_doc_eq_fresh"] == "true" for r in sub)
    print(f"  {t:20s}: n={n:3d} before={bb:3d} | StrictRe ok={sok:3d} fresh={sfresh:3d} | DeltaRe ok={dok:3d} fresh={dfresh:3d}")

print("\n=== 3. toggle_made_after.tsv ===")
t3 = load("toggle_made_after.tsv")
moved = [r for r in t3 if r["copy_moved_to_orig"] == "true"]
print(f"total={len(t3)}, copy_moved_to_orig={len(moved)}")
c3 = Counter((r["scenario"], r["toggle"], r["variant"], r["built_after"], r["landed_where"]) for r in t3)
for k, v in sorted(c3.items()):
    print(f"  {k}: {v}")

print("\n=== 4. toggle_keep_off.tsv ===")
t4 = load("toggle_keep_off.tsv")
for r in t4:
    print(
        f"  {r['stock']:9s} w={r['whole_body']:5s} {r['plane_mode']:14s} {r['kind']:14s} "
        f"inst1={r['copy_has_inst1']:5s} dist={r['distinguishable']:14s} "
        f"surv={r['copy_survives_keep_on']:5s} stays={r['copy_stays_on_copy']:5s} "
        f"| pre={r['pre_insert_orig_pick']} | koff={r['keep_off_copy_pick']} | err={r['keep_on_err']}"
    )

print("\n=== 6. toggle_nested_merged.tsv ===")
t6 = load("toggle_nested_merged.tsv")
c6 = Counter((r["group"], r["toggle"], r["before_ok"], r["raw_after_ok"], r["strict_after_ok"], r["delta_after_ok"], r["place_ok"]) for r in t6)
for k, v in sorted(c6.items()):
    print(f"  {k}: {v}")
print("Nested/merged cells where delta!=true or raw!=delta or strict!=delta:")
for r in t6:
    if r["delta_after_ok"] != "true" or r["raw_after_ok"] != r["delta_after_ok"] or r["strict_after_ok"] != r["delta_after_ok"]:
        print(
            f"  {r['group']:16s} {r['case']:28s} {r['pick_or_later']:17s} {r['toggle']:28s} "
            f"raw={r['raw_after_ok']:5s} strict={r['strict_after_ok']:5s} delta={r['delta_after_ok']:5s} "
            f"place={r['place_ok']:5s} | derr={r['delta_err'][:90]}"
        )
