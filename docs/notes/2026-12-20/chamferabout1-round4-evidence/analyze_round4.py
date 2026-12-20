import csv
from collections import Counter, defaultdict

base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4"

def load(p):
    with open(p) as f:
        return list(csv.DictReader(f, delimiter="\t"))

# 1. Item 1: noise analysis
noise = load(f"{base}/item1_noise.tsv")
print(f"=== ITEM 1: VOLUME NOISE ({len(noise)} cells) ===")
for flag, label in [
    ("world_cut_bad", "World-origin cutter |err| >= |exact|"),
    ("world_win_bad", "World-origin step |err| >= check_volume slack"),
    ("loc_step_cut_bad", "Local (step mid) cutter |err| >= |exact|"),
    ("loc_self_cut_bad", "Local (cutter mid) cutter |err| >= |exact|"),
    ("loc_win_bad", "Local (step mid) step |err| >= check_volume slack"),
]:
    cnt = sum(1 for r in noise if r[flag] == "true")
    print(f"  {label:50s}: {cnt:4d} / {len(noise)}")

# Check worst relative/absolute errors for world vs local_step vs local_self
w_cut_neg = sum(1 for r in noise if float(r["cut_world"]) <= 0 and float(r["cut_exact"]) > 0)
ls_cut_neg = sum(1 for r in noise if float(r["cut_loc_step"]) <= 0 and float(r["cut_exact"]) > 0)
lself_cut_neg = sum(1 for r in noise if float(r["cut_loc_self"]) <= 0 and float(r["cut_exact"]) > 0)
print(f"  Cutter <= 0 when exact > 0: world={w_cut_neg}, loc_step={ls_cut_neg}, loc_self={lself_cut_neg}")

# Breakdown of world_cut_bad by place & size
by_place_wcut = Counter(r["place"] for r in noise if r["world_cut_bad"] == "true")
print("  world_cut_bad by place:", dict(sorted(by_place_wcut.items())))
by_place_wwin = Counter(r["place"] for r in noise if r["world_win_bad"] == "true")
print("  world_win_bad by place:", dict(sorted(by_place_wwin.items())))
by_place_lscut = Counter(r["place"] for r in noise if r["loc_step_cut_bad"] == "true")
print("  loc_step_cut_bad by place:", dict(sorted(by_place_lscut.items())))

# Check whether abs_sum_err = 1e-12 * abs_sum catches EVERY local_step error!
step_uncaught = 0
self_uncaught = 0
max_ratio_step = 0.0
max_ratio_self = 0.0
for r in noise:
    ce = float(r["cut_exact"])
    cls = float(r["cut_loc_step"])
    clself = float(r["cut_loc_self"])
    as_step = float(r["cut_abs_step"])
    as_self = float(r["cut_abs_self"])
    if as_step > 0:
        max_ratio_step = max(max_ratio_step, abs(cls - ce) / as_step)
    if as_self > 0:
        max_ratio_self = max(max_ratio_self, abs(clself - ce) / as_self)
    if cls <= 0 and ce > 0 and abs(cls) > 1e-12 * as_step:
        step_uncaught += 1
    if clself <= 0 and ce > 0 and abs(clself) > 1e-12 * as_self:
        self_uncaught += 1
print(f"  max |err|/abs_sum: loc_step={max_ratio_step:.3e}, loc_self={max_ratio_self:.3e}")
print(f"  cutter<=0 outside 1e-12*abs_sum: loc_step={step_uncaught}, loc_self={self_uncaught}")

# Stock and Result max |err|/abs_sum
max_stk_rat = max(abs(float(r["stk_loc"]) - float(r["stk_exact"])) / max(float(r["stk_abs"]), 1e-30) for r in noise)
res_rows = [r for r in noise if r["res_exact"] != "NaN"]
max_res_rat = max(abs(float(r["res_loc"]) - float(r["res_exact"])) / max(float(r["res_abs"]), 1e-30) for r in res_rows) if res_rows else 0.0
print(f"  stock max |err|/abs_sum={max_stk_rat:.3e}; result max |err|/abs_sum={max_res_rat:.3e}")

# 2. Item 2: checks comparison (main vs head)
try:
    cm = load(f"{base}/item2_checks_main.tsv")
    ch = load(f"{base}/item2_checks_head.tsv")
    print(f"\n=== ITEM 2: CHECKS MAIN ({len(cm)}) vs HEAD ({len(ch)}) ===")
    for route in ["app", "mo"]:
        st_k = f"{route}_st"
        kd_k = f"{route}_kind"
        refused_right = Counter()
        passed_unch = 0
        for rm, rh in zip(cm, ch):
            if rm[st_k] == "ok" and rh[st_k] == "err":
                # check if main was changed or unchanged
                d = float(rm["mo_mid_dist"]) if rm["mo_mid_dist"] != "-" else -1
                cl = rm["mo_closed"] == "true"
                if cl and d > 0.1 * float(rm["hand_exp"]):
                    refused_right[rh[kd_k]] += 1
                else:
                    refused_right[f"unch_or_open:{rh[kd_k]}"] += 1
            elif rm[st_k] == "ok" and rh[st_k] == "ok":
                d = float(rm["mo_mid_dist"]) if rm["mo_mid_dist"] != "-" else -1
                cl = rm["mo_closed"] == "true"
                if not cl or d < 1e-12:
                    passed_unch += 1
        print(f"  [{route}] main=ok -> head=err breakdown: {dict(refused_right)} | main=ok(unch/open) -> head=ok: {passed_unch}")
except FileNotFoundError:
    print("item2_checks_main.tsv not yet written")

# 3. Item 7: Properties figures on main's shown bodies
try:
    props = load(f"{base}/item7_props.tsv")
    print(f"\n=== ITEM 7: PROPERTIES FIGURES ({len(props)} shown rows) ===")
    for route in ["app", "mesh_only"]:
        sub = [r for r in props if r["route"] == route]
        v_out = [r for r in sub if r["vol_out_step"] == "true"]
        a_out = [r for r in sub if r["area_out_step"] == "true"]
        print(f"  [{route}] total={len(sub)}, vol_outside_step={len(v_out)}, area_outside_step={len(a_out)}")
        if v_out:
            by_ps = Counter((r["place"], r["stock"]) for r in v_out)
            print("    vol_outside_step by (place, stock):", dict(sorted(by_ps.items())[:15]))
            print("    sample vol_outside_step:")
            for r in v_out[:8]:
                print(f"      {r['place']:12s} {r['stock']:9s} {r['tool']:7s} s={r['size']:6s} ref={r['ref_vol']} shown={r['shown_vol']} err={r['vol_err']} step={r['vol_step']} written={r['written_vol']} miss={r['vol_miss']}")
        if a_out:
            by_ps = Counter((r["place"], r["stock"]) for r in a_out)
            print("    area_outside_step by (place, stock):", dict(sorted(by_ps.items())[:15]))
except FileNotFoundError:
    print("item7_props.tsv not yet written")
