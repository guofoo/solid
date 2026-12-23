#!/usr/bin/env python3
"""Compare trial vs main probe TSVs for Review DT (Items 2, 3, 4, 5, 8, 11, 12)."""
import csv
import os
import sys

OUT = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt"

def load(name, tag):
    p = os.path.join(OUT, f"{name}_{tag}.tsv")
    with open(p) as f:
        return list(csv.DictReader(f, delimiter="\t"))

def item2():
    # Import independent hand arithmetic
    sys.path.insert(0, OUT)
    import item2_hand
    hand = {(r["name"], r["entry"]): (r["group"],) + item2_hand.hand_case(r) for r in item2_hand.ROWS}
    tr = {(r["case"], r["entry"]): r for r in load("item2", "trial")}
    mn = {(r["case"], r["entry"]): r for r in load("item2", "main")}
    print("=== ITEM 2: 30 ROWS BY INDEPENDENT ARITHMETIC ===")
    trial_written = 0
    trial_within = 0
    trial_outside = 0
    trial_refused = 0
    wrong_main_refused_trial = []
    for r in item2_hand.ROWS:
        k = (r["name"], r["entry"])
        grp, hv, ha = hand[k]
        rt, rm = tr[k], mn[k]
        def status(row):
            if row["route"] == "refused":
                return "refused"
            sv, sa = float(row["shownV"]), float(row["shownA"])
            stv, sta = float(row["stepV"]), float(row["stepA"])
            okv = abs(sv - hv) <= stv + 1e-9
            oka = abs(sa - ha) <= sta + 1e-9
            return "within" if (okv and oka) else "outside"
        st, sm = status(rt), status(rm)
        if st == "refused":
            trial_refused += 1
        else:
            trial_written += 1
            if st == "within":
                trial_within += 1
            else:
                trial_outside += 1
        if sm == "outside" and st == "refused":
            wrong_main_refused_trial.append((k, grp, hv, ha, rm, rt))
        print(f"{grp:10s} {k[0]:24s} {k[1]:4s} | handV={hv:10.3f} handA={ha:10.3f} | main={sm:7s}({rm['route']:7s}) V={rm['shownV']:10s} A={rm['shownA']:10s} | trial={st:7s}({rt['route']:7s}) V={rt['shownV']:10s} A={rt['shownA']:10s}")
    print(f"\nTrial summary: {trial_written} written ({trial_within} within, {trial_outside} outside), {trial_refused} refused.")
    print(f"\nWrong on main & refused on trial ({len(wrong_main_refused_trial)} rows):")
    for k, grp, hv, ha, rm, rt in wrong_main_refused_trial:
        print(f"  {k[0]} ({k[1]}): hand V={hv:.3f} A={ha:.3f} | main V={rm['shownV']} (raw {rm['rawV']}, step {rm['stepV']}), A={rm['shownA']} (raw {rm['rawA']}, step {rm['stepA']}) | trial={rt['refusal']}")

def item3():
    tr = load("item3", "trial")
    mn = load("item3", "main")
    print("\n=== ITEM 3: RULE 1 STOCKS & TRANSFORMS ===")
    m_map = {(r["case"], r["transform"], r["entry"]): r for r in mn}
    bad = 0
    for rt in tr:
        k = (rt["case"], rt["transform"], rt["entry"])
        rm = m_map[k]
        exp_b = rt["expect_build"] == "true"
        got_b = rt["route"] != "refused"
        hv = float(rt["handV"])
        ok = (got_b == exp_b)
        if got_b:
            sv = float(rt["shownV"])
            step = float(rt["stepV"])
            ok = ok and (abs(sv - hv) <= step + 1e-9)
        if not ok:
            bad += 1
            print("  MISMATCH:", k, rt)
        if rt["transform"] == "base" or rt["transform"] in ("rot_x30", "rot_z90", "mirror_yz", "move_1m", "move_1km", "move_100km"):
            print(f"  {rt['case']:16s} {rt['transform']:10s} {rt['entry']:4s} exp={rt['expect_build']:5s} | main={rm['route']:7s} V={rm['shownV']:10s} | trial={rt['route']:7s} V={rt['shownV']:10s} step={rt['stepV']:8s} ref={rt['refusal'][:40]}")
    print(f"Total rows={len(tr)}, mismatches={bad}")

def item4():
    tr = {(r["part"], r["entry"]): r for r in load("item4", "trial")}
    mn = {(r["part"], r["entry"]): r for r in load("item4", "main")}
    print("\n=== ITEM 4: PARTS A PERSON MAKES ===")
    counts = {"right_both": 0, "wrong_main_refused_trial": 0, "right_main_refused_trial": 0,
              "wrong_both": 0, "refused_both": 0, "wrong_main_right_trial": 0,
              "refused_main_right_trial": 0, "other": 0}
    lists = {k: [] for k in counts}

    def ok(r):
        if r["route"] == "refused":
            return "refused"
        hv = float(r["handV"])
        sv = float(r["shownV"])
        step = float(r["stepV"])
        if abs(sv - hv) <= step + 1e-9:
            return "right"
        return "wrong"

    for k in tr:
        rt, rm = tr[k], mn[k]
        st, sm = ok(rt), ok(rm)
        if sm == "right" and st == "right":
            cat = "right_both"
        elif sm == "wrong" and st == "refused":
            cat = "wrong_main_refused_trial"
        elif sm == "right" and st == "refused":
            cat = "right_main_refused_trial"
        elif sm == "wrong" and st == "wrong":
            cat = "wrong_both"
        elif sm == "refused" and st == "refused":
            cat = "refused_both"
        elif sm == "wrong" and st == "right":
            cat = "wrong_main_right_trial"
        elif sm == "refused" and st == "right":
            cat = "refused_main_right_trial"
        else:
            cat = "other"
        counts[cat] += 1
        lists[cat].append((k, rm, rt))
    print("COUNTS:", counts)
    for cat in ["right_main_refused_trial", "wrong_both", "wrong_main_right_trial", "refused_main_right_trial", "wrong_main_refused_trial", "other"]:
        if lists[cat]:
            print(f"\n--- {cat} ({len(lists[cat])}) ---")
            for k, rm, rt in lists[cat]:
                print(f"  {k[0]:28s} {k[1]:4s}: hand={rm['handV']} | main={rm['route']}/{rm['rawV']} (shown {rm['shownV']} step {rm['stepV']}) | trial={rt['route']}/{rt['rawV']} (shown {rt['shownV']} step {rt['stepV']}) ref={rt['refusal']}")

def item5():
    tr = load("item5", "trial")
    mn = {(r["group"], r["case"]): r for r in load("item5", "main")}
    print("\n=== ITEM 5: EXEMPTIONS & BOUNDARIES ===")
    for rt in tr:
        rm = mn[(rt["group"], rt["case"])]
        hv = float(rt["handV"])
        diff_t = "-" if rt["rawV"] == "-" else f"{float(rt['rawV']) - hv:+.6f}"
        diff_m = "-" if rm["rawV"] == "-" else f"{float(rm['rawV']) - hv:+.6f}"
        if rt["group"] not in ("convex", "orthogonal") or rt["route"] != rm["route"] or (rt["rawV"] != "-" and abs(float(rt["rawV"]) - hv) > 1e-3):
            print(f"  {rt['group']:22s} {rt['case']:32s} hand={hv:11.3f} | main={rm['route']:7s} dV={diff_m:11s} step={rm['stepV']:8s} | trial={rt['route']:7s} dV={diff_t:11s} step={rt['stepV']:8s} ref={rt['refusal'][:45]}")
    conv_ok = sum(1 for r in tr if r["group"] == "convex" and r["route"] == "tri" and abs(float(r["rawV"]) - float(r["handV"])) < 1e-3)
    orth_ok = sum(1 for r in tr if r["group"] == "orthogonal" and r["route"] == "tri" and abs(float(r["rawV"]) - float(r["handV"])) < 1e-3)
    print(f"Convex exact-within-1e-3: {conv_ok}/20; Orthogonal exact-within-1e-3: {orth_ok}/20")

def item8():
    tr = load("item8", "trial")
    mn = {(r["stock"], r["dist"], r["entry"]): r for r in load("item8", "main")}
    print("\n=== ITEM 8: FAR OUT ===")
    for rt in tr:
        rm = mn[(rt["stock"], rt["dist"], rt["entry"])]
        print(f"  {rt['stock']:18s} {rt['dist']:5s} {rt['entry']:4s} | main={rm['route']:7s} V={rm['shownV']:10s} ({rm['refusal']}) | trial={rt['route']:7s} V={rt['shownV']:10s} ({rt['refusal']})")

def item11():
    tr = load("item11", "trial")
    mn = {r["case"]: r for r in load("item11", "main")}
    print("\n=== ITEM 11: CPU COST (20 TRIANGLE SHELLS, 5 RUNS EACH) ===")
    tot_m = 0.0
    tot_t = 0.0
    for rt in tr:
        rm = mn[rt["case"]]
        cm = float(rm["cpu_s_x5"])
        ct = float(rt["cpu_s_x5"])
        tot_m += cm
        tot_t += ct
        print(f"  {rt['case']:22s} | main={rm['route']:7s} {cm*200:6.2f} ms/build | trial={rt['route']:7s} {ct*200:6.2f} ms/build")
    print(f"TOTAL (100 builds): main={tot_m:.4f}s, trial={tot_t:.4f}s (ratio {tot_t/tot_m:.3f}x)")

def item12():
    tr = load("item12", "trial")
    mn = {(r["label"], r["entry"]): r for r in load("item12", "main")}
    print("\n=== ITEM 12: CHANGELOG EXAMPLES ===")
    for rt in tr:
        rm = mn[(rt["label"], rt["entry"])]
        print(f"  {rt['label']:24s} {rt['entry']:4s} | main={rm['route']:7s} V={rm['shownV']:10s} A={rm['shownA']:10s} | trial={rt['route']:7s} V={rt['shownV']:10s} A={rt['shownA']:10s} ({rt['refusal'][:45]})")

if __name__ == "__main__":
    cmds = sys.argv[1:] or ["2", "3", "4", "5", "8", "11", "12"]
    for c in cmds:
        {"2": item2, "3": item3, "4": item4, "5": item5, "8": item8, "11": item11, "12": item12}[c]()
