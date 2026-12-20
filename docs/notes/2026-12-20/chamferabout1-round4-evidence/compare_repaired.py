import csv
from collections import Counter

base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4"
cm = list(csv.DictReader(open(f"{base}/item2_checks_main.tsv"), delimiter="\t"))
ch = list(csv.DictReader(open(f"{base}/item2_checks_head.tsv"), delimiter="\t"))
cr = list(csv.DictReader(open(f"{base}/item2_checks_repaired.tsv"), delimiter="\t"))

print(f"Rows: main={len(cm)}, head={len(ch)}, repaired={len(cr)}")
for route in ["app", "mo"]:
    st_k = f"{route}_st"
    kd_k = f"{route}_kind"
    h_ref_right = Counter()
    r_ref_right = Counter()
    r_ref_unch = Counter()
    r_pass_unch = Counter()
    r_pass_right = 0
    for rm, rh, rr in zip(cm, ch, cr):
        if rm[st_k] != "ok":
            continue
        d = float(rm["mo_mid_dist"]) if rm["mo_mid_dist"] != "-" else -1
        cl = rm["mo_closed"] == "true"
        is_right = cl and d > 0.1 * float(rm["hand_exp"])
        if is_right:
            if rh[st_k] == "err":
                h_ref_right[rh[kd_k]] += 1
            if rr[st_k] == "err":
                r_ref_right[rr[kd_k]] += 1
                print(f"  !! REPAIRED REFUSED RIGHT [{route}]: {rm['place']} {rm['stock']} {rm['tool']} s={rm['size']} d={d:.3e} msg={rr[f'{route}_msg']}")
            else:
                r_pass_right += 1
        else:
            if rr[st_k] == "err":
                r_ref_unch[rr[kd_k]] += 1
            else:
                r_pass_unch[(rm["stock"], rm["tool"], rm["size"])] += 1
    print(f"\n[{route}] Right on main -> HEAD refused: {dict(h_ref_right)}")
    print(f"[{route}] Right on main -> REPAIRED ok={r_pass_right}, refused={dict(r_ref_right)}")
    print(f"[{route}] Unch/open on main -> REPAIRED refused={dict(r_ref_unch)}, ok(silent band)={sum(r_pass_unch.values())}")
    for k, v in sorted(r_pass_unch.items()):
        print(f"    silent-band pass: {k}: {v}")

# Also check translation invariance across all 16 places for EVERY (stock, tool, size) on REPAIRED!
by_sts = {}
for rr in cr:
    k = (rr["stock"], rr["tool"], rr["size"])
    by_sts.setdefault(k, []).append((rr["place"], rr["mo_st"], rr["mo_kind"]))

inv_diffs = 0
for k, vals in sorted(by_sts.items()):
    kinds = set((st, kd) for _, st, kd in vals)
    if len(kinds) > 1:
        inv_diffs += 1
        print(f"  PLACE DIFF {k}: {Counter((st, kd) for _, st, kd in vals)}")
print(f"\nTranslation invariance check across 16 places x 80 (stock,tool,size): {inv_diffs} combos vary by place")
