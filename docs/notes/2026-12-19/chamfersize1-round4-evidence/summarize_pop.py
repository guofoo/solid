import csv

base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1-r4"

def load(p):
    with open(p) as f:
        return list(csv.DictReader(f, delimiter="\t"))

ms = {r["id"]: r for r in load(f"{base}/pop_main.tsv")}
hs = {r["id"]: r for r in load(f"{base}/pop_head.tsv")}
cs = load(f"{base}/pop_change.tsv")

def is_right_exact(r, hand_str, expect_exact):
    if r["status"] != "ok" or r["exact"] != "true":
        return False
    if expect_exact != "true":
        return False
    if hand_str == "-":
        return True
    return abs(float(r["volume"]) - float(hand_str)) < 1e-3

out_rows = []
counts_head = {}
counts_chg = {}

for rc in cs:
    cid = rc["id"]
    rm = ms[cid]
    rh = hs[cid]
    hand = rc["hand_vol"]
    exp = rc["expect_exact"]
    m_ex = (rm["status"] == "ok" and rm["exact"] == "true")
    h_ex = (rh["status"] == "ok" and rh["exact"] == "true")
    c_ex = (rc["status"] == "ok" and rc["exact"] == "true")
    m_right = is_right_exact(rm, hand, exp)
    h_right = is_right_exact(rh, hand, exp)
    c_right = is_right_exact(rc, hand, exp)

    def verdict(ex, right, vol_str):
        if ex and not right:
            return "wrong"
        if m_ex and m_right:
            if ex and right and abs(float(vol_str) - float(rm["volume"])) < 1e-6:
                return "kept"
            else:
                return "lost"
        if m_ex and not m_right:
            if not ex:
                return "caught"
            else:
                return "fixed"
        if not m_ex and ex and right:
            return "gained"
        return "not_exact_both"

    vh = verdict(h_ex, h_right, rh["volume"])
    vc = verdict(c_ex, c_right, rc["volume"])
    counts_head[vh] = counts_head.get(vh, 0) + 1
    counts_chg[vc] = counts_chg.get(vc, 0) + 1

    out_rows.append({
        "id": cid,
        "stock": rc["stock"],
        "pick_kind": rc["pick_kind"],
        "size": rc["size"],
        "hand_vol": hand,
        "main_exact": rm["exact"],
        "main_vol": rm["volume"],
        "head_exact": rh["exact"],
        "head_vol": rh["volume"],
        "head_verdict": vh,
        "change_exact": rc["exact"],
        "change_vol": rc["volume"],
        "change_unmeasured": rc["unmeasured"],
        "change_verdict": vc,
        "change_reason": rc["reason"],
    })

cols = list(out_rows[0].keys())
with open(f"{base}/round4_population.tsv", "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=cols, delimiter="\t")
    w.writeheader()
    w.writerows(out_rows)

print("TOTAL CELLS:", len(out_rows))
print("HEAD VERDICTS:  ", counts_head)
print("CHANGE VERDICTS:", counts_chg)
print("\n--- NON-KEPT / FIXED / UNMEASURED ROWS ON CHANGE ---")
for r in out_rows:
    if r["change_verdict"] != "kept" or r["head_verdict"] != "kept" or int(r["change_unmeasured"]) > 0:
        cid = r["id"]
        me, mv = r["main_exact"], r["main_vol"]
        hv = r["head_verdict"]
        ce, cv, cu, cvd = r["change_exact"], r["change_vol"], r["change_unmeasured"], r["change_verdict"]
        hd = r["hand_vol"]
        print(f"{cid:34s} main=({me:5s},{mv:>12s}) head=({hv:14s}) chg=({ce:5s},{cv:>12s},unm={cu},{cvd:14s}) hand={hd:>12s}")
