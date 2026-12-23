import sys

DIR = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df"

def read_tsv(path):
    rows = {}
    order = []
    with open(path) as f:
        hdr = f.readline().rstrip("\n").split("\t")
        for line in f:
            parts = line.rstrip("\n").split("\t")
            d = dict(zip(hdr, parts))
            key = (d["name"], d.get("kind", "loft"))
            rows[key] = d
            order.append(key)
    return order, rows

print("=== ITEM 2: 30 Lofts joined anew ===")
ord2, t2 = read_tsv(f"{DIR}/item2_trial.tsv")
_, b2 = read_tsv(f"{DIR}/item2_base.tsv")
bad2 = 0
for key in ord2:
    tr = t2[key]
    ba = b2[key]
    hand = float(tr["hand_vol"])
    if tr["route"] == "ERR":
        bad2 += 1
        print(f"FAIL {key[0]}: trial ERR {tr['reason']}")
        continue
    tvw, tvs = float(tr["vw"]), float(tr["vs"])
    tsv, tse = float(tr["sv_val"]), float(tr["sv_err"])
    bvw, bvs = (float(ba["vw"]), float(ba["vs"])) if ba["route"] != "ERR" else (0.0, 0.0)
    ok_step = abs(tvw - hand) <= tvs * (1.0 + 1e-9)
    ok_err = abs(tsv - hand) <= tse + 1e-9 * max(1.0, abs(hand))
    if not ok_step or not ok_err:
        bad2 += 1
    status = "OK" if (ok_step and ok_err) else "FAIL"
    print(f"{status:4s} {key[0]:26s} hand={hand:12.4f}  trial={tr['route']:5s} {tvw:12.4f} (step {tvs:g}, err {tse:.4g}, diff={tvw-hand:+.4g})  base={ba['route']:5s} {bvw:12.4f} (step {bvs:g})")
print(f"Item 2 summary: {len(ord2)} cases, {bad2} failures")

print("\n=== ITEM 3: 22 Lofts built as before / near edge ===")
ord3, t3 = read_tsv(f"{DIR}/item3_trial.tsv")
_, b3 = read_tsv(f"{DIR}/item3_base.tsv")
names3 = []
for n, k in ord3:
    if n not in names3:
        names3.append(n)

as_before_count = 0
joined_anew_count = 0
as_before_mismatches = []
joined_anew_bad = []

def bit_same(tr, ba):
    fields = ["route", "vol_bits", "area_bits", "centre_bits", "vw", "vs", "aw", "as", "sc0", "sc_err", "cs", "reason"]
    diffs = []
    for fld in fields:
        if tr[fld] != ba[fld]:
            diffs.append(f"{fld}: trial={tr[fld]} vs base={ba[fld]}")
    return diffs

for n in names3:
    tr_l = t3[(n, "loft")]
    ba_l = b3[(n, "loft")]
    diffs_l = bit_same(tr_l, ba_l)
    if not diffs_l:
        as_before_count += 1
        sub_diffs = []
        for k in ["shell", "fillet", "chamfer", "hole"]:
            d = bit_same(t3[(n, k)], b3[(n, k)])
            if d:
                sub_diffs.append((k, d))
        if sub_diffs:
            as_before_mismatches.append((n, sub_diffs))
            print(f"AS-BEFORE-MISMATCH {n}: loft identical, downstream diffs: {sub_diffs}")
        else:
            print(f"AS-BEFORE-OK       {n:22s} loft={tr_l['route']} {tr_l['vw']}  shell={t3[(n,'shell')]['route']}:{t3[(n,'shell')]['vw']}  fillet={t3[(n,'fillet')]['route']}:{t3[(n,'fillet')]['vw']}  chamfer={t3[(n,'chamfer')]['route']}:{t3[(n,'chamfer')]['vw']}  hole={t3[(n,'hole')]['route']}:{t3[(n,'hole')]['vw']}")
    else:
        joined_anew_count += 1
        hand = float(tr_l["hand_vol"])
        tvw, tvs = float(tr_l["vw"]), float(tr_l["vs"])
        ok = tr_l["route"] != "ERR" and abs(tvw - hand) <= tvs * (1.0 + 1e-9)
        if not ok:
            joined_anew_bad.append((n, hand, tr_l))
        print(f"JOINED-ANEW {'OK' if ok else 'FAIL'}   {n:22s} hand={hand:12.6f}  trial={tr_l['route']}:{tvw} (step {tvs:g})  base={ba_l['route']}:{ba_l['vw']} (step {ba_l['vs']})  shell_t={t3[(n,'shell')]['route']}:{t3[(n,'shell')]['vw']} shell_b={b3[(n,'shell')]['route']}:{b3[(n,'shell')]['vw']}")

print(f"Item 3 summary: {len(names3)} Lofts: {as_before_count} as-before ({len(as_before_mismatches)} downstream mismatches), {joined_anew_count} joined-anew ({len(joined_anew_bad)} out of step)")
