#!/usr/bin/env python3
"""Unified Item 3 scorer across main (d0ec362f), round 6 (93ae37ab), and Trial S (64f49ef4)."""
import csv, gzip, math, re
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
    "The edge is no longer at the stored point",
    "could not verify",
)

def is_main_words(msg):
    return any(p in msg for p in MAIN_WORDS_PHRASES)

def parse_pt(s):
    m = re.search(r"\((-?\d+\.\d+),(-?\d+\.\d+),(-?\d+\.\d+)\)", s)
    return tuple(float(m.group(i)) for i in (1, 2, 3)) if m else None

def dist(a, b):
    return max(abs(a[i] - b[i]) for i in range(3))

# 1. dr_item2 (10,560 cells)
def load_item2(p):
    op = gzip.open if str(p).endswith(".gz") else open
    with op(p, "rt") as f:
        return {(r["seed"], r["repeat"], r["gap"], r["stock"], r["reader"], r["slot"], r["state"]): r
                for r in csv.DictReader(f, delimiter="\t")}

m2 = load_item2(TABLES / "dr_item2-main.tsv")
r6_2 = load_item2(R6_ITEM2)
s2 = load_item2(TABLES / "dr_item2-solo.tsv")

def cls_item2(r):
    if r["status"] == "AT": return "AT"
    if r["status"] == "OFF": return "ELSEWHERE"
    if r["status"] == "FAIL" and is_main_words(r["info"]): return "MAIN_WORDS"
    return "OTHER"

# 2. Score dr2_item5_6_7::ITEM5_CLASS_TABLE (24 edited cells)
def score_class():
    res = {"main": Counter(), "r6": Counter(), "S": Counter()}
    lost = {"r6": 0, "S": 0}
    rows_by_tag = {}
    for tag in ("main", "r6", "solo"):
        rows = {}
        for ln in (TABLES / f"dr2_item5_6_7-{tag}.tsv").read_text().splitlines():
            if not ln.startswith("I5\t"): continue
            p = ln.split("\t")
            k = tuple(p[1:5])
            hand = parse_pt(p[5])
            edit_idx = [i for i, x in enumerate(p) if x.startswith("EDIT:")][0]
            edit_st = p[edit_idx]
            rest = "\t".join(p[edit_idx:])
            rows[k] = (hand, edit_st, rest)
        rows_by_tag[tag] = rows
    for k in rows_by_tag["main"]:
        cls_map = {}
        for tname, tag in [("main", "main"), ("r6", "r6"), ("S", "solo")]:
            hand, edit_st, rest = rows_by_tag[tag][k]
            if edit_st == "EDIT:OK":
                pt = parse_pt(rest)
                c = "AT" if pt and dist(pt, hand) < 1e-2 else "ELSEWHERE"
            elif is_main_words(rest):
                c = "MAIN_WORDS"
            else:
                c = "OTHER"
            res[tname][c] += 1
            cls_map[tname] = c
        for tname in ("r6", "S"):
            if cls_map["main"] == "AT" and cls_map[tname] != "AT":
                lost[tname] += 1
    return res, lost

# 3. Score dr2_item1 (34 rows)
def score_dr2_item1():
    hands = {
        "F1_made": (3.152963, 15.0, 8.488747),
        "F1_edited": (3.152963, 10.0, 8.488747),
        "F1_reopened": (3.152963, 10.0, 8.488747),
        "F1_undone": (3.152963, 15.0, 8.488747),
        "F1_redone": (3.152963, 10.0, 8.488747),
        "F2_made": (-3.487543, 0.0, 15.0),
        "F2_edited": (-3.487543, 0.0, 15.0),
        "F2_reopened": (-3.487543, 0.0, 15.0),
        "F2_undone": (-3.487543, 0.0, 15.0),
        "F2_redone": (-3.487543, 0.0, 15.0),
    }
    def hand_of(k):
        if k in hands: return hands[k]
        x = 14.487543 if ("(+1)" in k or "undone" in k) else 13.487543
        z = 7.0 if "h10_" in k else 10.0
        return (x, 0.0, z)
    return score_kv_probe("dr2_item1", hand_of, tol=0.01)

def score_kv_probe(name, hand_fn, tol=0.01):
    res = {"main": Counter(), "r6": Counter(), "S": Counter()}
    lost = {"r6": 0, "S": 0}
    elsewhere_s = []
    lost_s = []
    data = {}
    for tag in ("main", "r6", "solo"):
        d = {}
        for ln in (TABLES / f"{name}-{tag}.tsv").read_text().splitlines():
            if not ln.strip() or ln.startswith("#") or ln.startswith("  "): continue
            p = ln.split("\t", 1)
            d[p[0]] = p[1] if len(p) > 1 else ""
        data[tag] = d
    for k in data["main"]:
        hand = hand_fn(k)
        if hand is None: continue
        cm = {}
        for tname, tag in [("main", "main"), ("r6", "r6"), ("S", "solo")]:
            v = data[tag].get(k, "")
            if v.startswith("OK\t"):
                pt = parse_pt(v)
                c = "AT" if pt and dist(pt, hand) < tol else "ELSEWHERE"
            elif is_main_words(v):
                c = "MAIN_WORDS"
            else:
                c = "OTHER"
            res[tname][c] += 1
            cm[tname] = c
        for tname in ("r6", "S"):
            if cm["main"] == "AT" and cm[tname] != "AT":
                lost[tname] += 1
                if tname == "S":
                    lost_s.append((k, data["main"][k], data["r6"][k], data["solo"][k]))
        if cm["S"] == "ELSEWHERE":
            elsewhere_s.append((k, hand, data["main"][k], data["r6"][k], data["solo"][k]))
    return res, lost, elsewhere_s, lost_s

# 4. Score dr2_item4 + dr2_item4b + dr2_item4c (edited ":after" cells)
def score_dr2_item4_all():
    hands = {
        "4A_cyl_lin:after": (-3.487543, 0.0, 7.0),
        "4A_sq_lin:after": (-1.0, 0.0, 9.0),
        "4A_cyl_mir:after": (-3.487543, 0.0, 7.0),
        "4A_sq_mir:after": (-1.0, 0.0, 9.0),
        "4B_cyl_Lfull_lin:after(hand z=7)": (-3.487543, 0.0, 7.0),
        "4B_sq_Lfull_lin:after(hand x=-1)": (-1.0, 0.0, 9.0),
        "4B_cyl_Lfull_mir:after(hand z=7)": (-3.487543, 0.0, 7.0),
        "4B_sq_Lfull_mir:after(hand x=-1)": (-1.0, 0.0, 9.0),
        "4C_hex_circ3_partial:after": (5.5, 0.0, 9.0),
        "4D_partial_stock_orig:after(hand z=5 or FAIL, jump=7.5)": (-3.487543, 0.0, 5.0),
        "4D_partial_stock_mir_copy:after(hand z=15 or FAIL, jump=12.5)": (-3.487543, 0.0, 15.0),
        "4D_wrap_body_cut_id:after(hand z=15 or FAIL, jump=12.5)": (-3.487543, 0.0, 15.0),
        "4E_later_hole_cap:after": (0.0, 0.0, 9.0),
        "4E_later_fillet_cyl:after": (-3.487543, 0.0, 5.0),
        "4E_later_chamfer_cyl:after": (-3.487543, 0.0, 5.0),
        "4E_later_chamfer_sq:after": (-0.5, 0.0, 9.0),
        "4E_later_shell_sq:after": (0.0, 0.0, 9.25),
        "4F_cyl_patcut:after(hand z=5)": (-3.487543, 0.0, 5.0),
        "4F_cyl_mircut:after(hand z=5)": (-3.487543, 0.0, 5.0),
        "4G_cyl_plate_and_topcut:after(hand z=6)": (-3.487543, 0.0, 6.0),
        "4H_joined_f_suspectA:after(hand local_u=0,v=10 or FAIL)": (2.182821, 10.0, 8.731283),
        "4H_2nd_axis_sq_cap:after": (0.0, 3.152963, 8.488747),
        "4H_2nd_axis_hex_cap:after": (0.0, 3.528167, 8.394946),
        "4H_2nd_axis_flat_side_Z:after(hand local_z=6 or FAIL, jump=5)": (-2.425356, 0.0, 6.790998),
        # 4b
        "S_B_stock_mir_ufalse:after": (-3.487543, 0.0, 15.0),
        "S_B_stock_mir_utrue:after": (-3.487543, 0.0, 15.0),
        "S_A_joined_f:after(hand=(2.182821,10.000000,8.731283) or FAIL)": (2.182821, 10.0, 8.731283),
        "4E_fillet_cyl_negX:after(hand z=6)": (-3.487543, 0.0, 6.0),
        "4E_chamfer_cyl_negX:after(hand z=6)": (-3.487543, 0.0, 6.0),
        "4E_chamfer_sq_negU:after(main moves, trial should FAIL)": (2.667892, 0.0, 8.610015),
        "4A_sq_tilted:after(hand u=-1.5)": (0.727607, 0.0, 9.095086),
        "4B_sq_tilted_Lfull:after(hand u=-1.5)": (0.727607, 0.0, 9.095086),
        "4B_cyl_circ5_Lfull:after(hand z=7)": (15.487543, 0.0, 7.0),
        # 4c
        "S_B_stock_linZ_c2:after(hand z=15 or FAIL, jump=12.5)": (-3.487543, 0.0, 15.0),
        "S_A_big:after(hand=(2.182821,10.000000,8.731283) or FAIL)": (2.182821, 10.0, 8.731283),
        "4B_cyl_circ5_R8_Lfull:after(hand z=7)": (11.487543, 0.0, 7.0),
    }
    tot = {"main": Counter(), "r6": Counter(), "S": Counter()}
    lost = {"r6": 0, "S": 0}
    else_s, lost_s = [], []
    for p in ("dr2_item4", "dr2_item4b", "dr2_item4c"):
        r, l, es, ls = score_kv_probe(p, lambda k: hands.get(k))
        for t in ("main", "r6", "S"): tot[t] += r[t]
        for t in ("r6", "S"): lost[t] += l[t]
        else_s.extend(es)
        lost_s.extend(ls)
    return tot, lost, else_s, lost_s

# 5. Score dn_item3 (50 rows) + dn_s1 (6 rows) + dn_cl (10 rows) + dn_bare (10 rows)
def score_dn():
    # Compute hand places from made state (and edit deltas) for dn_item3, dn_item5, dn_s1, dn_cl, dn_bare
    def parse_dn(name, tag):
        rows = {}
        for ln in (TABLES / f"{name}-{tag}.tsv").read_text().splitlines():
            if not ln.strip(): continue
            p = ln.split("\t")
            if len(p) < 3 or p[1] == "ids": continue
            rows[(p[0], p[1])] = "\t".join(p[2:])
        return rows
    # Expected hand coords for dn_item3, dn_s1, dn_cl, dn_bare
    dn_hands = {
        # dn_item3
        ("I3_stock_wall_trims_boss_top_centre", "made"): (-18.0, 5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_centre", "edit"): (-18.0, -5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_centre", "undo"): (-18.0, 5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_centre", "redo"): (-18.0, -5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_centre", "reopen"): (-18.0, -5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_offset", "made"): (-17.0, 5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_offset", "edit"): (-17.0, -5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_offset", "undo"): (-17.0, 5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_offset", "redo"): (-17.0, -5.0, 19.0),
        ("I3_stock_wall_trims_boss_top_offset", "reopen"): (-17.0, -5.0, 19.0),
        ("I3_cut_after_pattern_boss_centre", "made"): (0.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_centre", "edit"): (-10.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_centre", "undo"): (0.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_centre", "redo"): (-10.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_centre", "reopen"): (-10.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_offset", "made"): (1.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_offset", "edit"): (-9.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_offset", "undo"): (1.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_offset", "redo"): (-9.0, -17.0, 19.0),
        ("I3_cut_after_pattern_boss_offset", "reopen"): (-9.0, -17.0, 19.0),
        ("I3_cut_after_pattern_cyl_orig", "made"): (0.0, 0.0, 6.0),
        ("I3_cut_after_pattern_cyl_orig", "edit"): (0.0, 0.0, 6.0),
        ("I3_cut_after_pattern_cyl_orig", "undo"): (0.0, 0.0, 6.0),
        ("I3_cut_after_pattern_cyl_orig", "redo"): (0.0, 0.0, 6.0),
        ("I3_cut_after_pattern_cyl_orig", "reopen"): (0.0, 0.0, 6.0),
        ("I3_stock_embeds_cyl_orig", "made"): (0.0, 0.0, 7.0),
        ("I3_stock_embeds_cyl_orig", "edit"): (0.0, 0.0, 7.0),
        ("I3_stock_embeds_cyl_orig", "undo"): (0.0, 0.0, 7.0),
        ("I3_stock_embeds_cyl_orig", "redo"): (0.0, 0.0, 7.0),
        ("I3_stock_embeds_cyl_orig", "reopen"): (0.0, 0.0, 7.0),
        ("I3_stock_embeds_cyl_orig_fe5", "made"): (0.0, 0.0, 9.0),
        ("I3_stock_embeds_cyl_orig_fe5", "edit"): (0.0, 0.0, 9.0),
        ("I3_stock_embeds_cyl_orig_fe5", "undo"): (0.0, 0.0, 9.0),
        ("I3_stock_embeds_cyl_orig_fe5", "redo"): (0.0, 0.0, 9.0),
        ("I3_stock_embeds_cyl_orig_fe5", "reopen"): (0.0, 0.0, 9.0),
        ("I3_cyl_embed_h12_orig", "made"): (0.0, 0.0, 9.5),
        ("I3_cyl_embed_h12_orig", "edit"): (0.0, 0.0, 9.5),
        ("I3_cyl_embed_h12_orig", "undo"): (0.0, 0.0, 9.5),
        ("I3_cyl_embed_h12_orig", "redo"): (0.0, 0.0, 9.5),
        ("I3_cyl_embed_h12_orig", "reopen"): (0.0, 0.0, 9.5),
        ("I3_mirror_cut_after_cyl_c2", "made"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut_after_cyl_c2", "edit"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut_after_cyl_c2", "undo"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut_after_cyl_c2", "redo"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut_after_cyl_c2", "reopen"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut2mm_c2", "made"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut2mm_c2", "edit"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut2mm_c2", "undo"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut2mm_c2", "redo"): (0.0, 0.0, 14.0),
        ("I3_mirror_cut2mm_c2", "reopen"): (0.0, 0.0, 14.0),
        # dn_s1
        ("S1x_circ6_R12_gap2_copy2", "made"): (7.743772, 13.412606, 5.0),
        ("S1x_circ6_R12_gap2_orig", "made"): (15.487543, 0.0, 5.0),
        ("S1x_circ6_R20_gap10_copy2", "made"): (11.743772, 20.340809, 5.0),
        ("S1x_circ6_R16_gap6_copy2", "made"): (9.743772, 16.876707, 5.0),
        ("S1x_circ3_120deg_R12_copy2", "made"): (-7.743772, 13.412606, 5.0),
        ("S1x_lin_x_gap0.5_copy2", "made"): (10.5, 3.487543, 5.0),
        # dn_cl
        ("CL_two_cyl_5up_second", "made"): (0.0, 0.0, 25.0),
        ("CL_two_cyl_5up_second", "edit"): (0.0, 0.0, 15.0),
        ("CL_two_cyl_5up_second", "undo"): (0.0, 0.0, 25.0),
        ("CL_two_cyl_5up_second", "redo"): (0.0, 0.0, 15.0),
        ("CL_two_cyl_5up_second", "reopen"): (0.0, 0.0, 15.0),
        ("CL_three_boss_last", "made"): (20.0, -15.0, 19.0),
        ("CL_three_boss_last", "edit"): (0.0, -15.0, 19.0),
        ("CL_three_boss_last", "undo"): (20.0, -15.0, 19.0),
        ("CL_three_boss_last", "redo"): (0.0, -15.0, 19.0),
        ("CL_three_boss_last", "reopen"): (0.0, -15.0, 19.0),
        # dn_bare
        ("B_radial_upper3_orig_unmarked=false_marks0", "made"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=false_marks0", "edit"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=false_marks0", "undo"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=false_marks0", "redo"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=false_marks0", "reopen"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=true_marks0", "made"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=true_marks0", "edit"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=true_marks0", "undo"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=true_marks0", "redo"): (0.0, 0.0, 7.0),
        ("B_radial_upper3_orig_unmarked=true_marks0", "reopen"): (0.0, 0.0, 7.0),
    }
    res = {"main": Counter(), "r6": Counter(), "S": Counter()}
    lost = {"r6": 0, "S": 0}
    for pname in ("dn_item3", "dn_s1", "dn_cl", "dn_bare"):
        dm, dr, ds = parse_dn(pname, "main"), parse_dn(pname, "r6"), parse_dn(pname, "solo")
        for k in dm:
            hand = dn_hands.get(k)
            if hand is None: continue
            cm = {}
            for tname, d in [("main", dm), ("r6", dr), ("S", ds)]:
                v = d.get(k, "")
                if v.startswith("("):
                    pt = parse_pt(v)
                    # fe5 made/undo is approximate (exact=false, z=9.449723) on all 3 trees
                    if k[0] == "I3_stock_embeds_cyl_orig_fe5" and k[1] in ("made", "undo"):
                        c = "AT" if pt and abs(pt[2] - 9.449723) < 0.01 else "ELSEWHERE"
                    else:
                        c = "AT" if pt and dist(pt, hand) < 0.01 else "ELSEWHERE"
                elif is_main_words(v):
                    c = "MAIN_WORDS"
                else:
                    c = "OTHER"
                res[tname][c] += 1
                cm[tname] = c
            for tname in ("r6", "S"):
                if cm["main"] == "AT" and cm[tname] != "AT":
                    lost[tname] += 1
    return res, lost

print("SUITE\tTREE\tAT\tMAIN_WORDS\tOTHER\tELSEWHERE\tLOST_FROM_MAIN")
for name, pred in [("dr_item2_sep (7920)", lambda k: float(k[2]) > 0), ("dr_item2_join (2640)", lambda k: float(k[2]) < 0)]:
    for tname, tbl in [("main", m2), ("r6", r6_2), ("S", s2)]:
        c = Counter(cls_item2(tbl[k]) for k in m2 if pred(k))
        l = sum(1 for k in m2 if pred(k) and cls_item2(m2[k]) == "AT" and cls_item2(tbl[k]) != "AT")
        print(f"{name}\t{tname}\t{c['AT']}\t{c['MAIN_WORDS']}\t{c['OTHER']}\t{c['ELSEWHERE']}\t{l}")

r_cls, l_cls = score_class()
for t in ("main", "r6", "S"):
    c = r_cls[t]
    print(f"class.rs (24 edited)\t{t}\t{c['AT']}\t{c['MAIN_WORDS']}\t{c['OTHER']}\t{c['ELSEWHERE']}\t{l_cls.get(t, 0)}")

r_i1, l_i1, es1, ls1 = score_dr2_item1()
for t in ("main", "r6", "S"):
    c = r_i1[t]
    print(f"dr2_item1 (34)\t{t}\t{c['AT']}\t{c['MAIN_WORDS']}\t{c['OTHER']}\t{c['ELSEWHERE']}\t{l_i1.get(t, 0)}")

r_i4, l_i4, es4, ls4 = score_dr2_item4_all()
for t in ("main", "r6", "S"):
    c = r_i4[t]
    print(f"dr2_item4abc_after (36)\t{t}\t{c['AT']}\t{c['MAIN_WORDS']}\t{c['OTHER']}\t{c['ELSEWHERE']}\t{l_i4.get(t, 0)}")

r_dn, l_dn = score_dn()
for t in ("main", "r6", "S"):
    c = r_dn[t]
    print(f"dn_item3+s1+cl+bare (76)\t{t}\t{c['AT']}\t{c['MAIN_WORDS']}\t{c['OTHER']}\t{c['ELSEWHERE']}\t{l_dn.get(t, 0)}")

print("S elsewhere in dr2_item1:", es1)
print("S lost in dr2_item1:", ls1)
print("S elsewhere in dr2_item4abc:", es4)
print("S lost in dr2_item4abc:", ls4)
