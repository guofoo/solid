#!/usr/bin/env python3
"""Compare probe_trial.out vs probe_main.out for Review CO second read."""
import csv
import math
import re
from pathlib import Path

SECOND = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/second")
NOTES = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/notes")

def parse_lines(path: Path):
    by_sec = {}
    for line in path.read_text().splitlines():
        if " | " in line:
            parts = [p.strip() for p in line.split(" | ")]
            sec = parts[0]
            by_sec.setdefault(sec, []).append(parts)
    return by_sec

def extract_field(s: str, key: str):
    m = re.search(rf"{key}=([^\s\]]+)", s)
    return m.group(1) if m else None

def main():
    trial = parse_lines(SECOND / "probe_trial.out")
    main_d = parse_lines(SECOND / "probe_main.out")

    # 1. ITEM 1
    print("=== ITEM 1 SUMMARY (new route) ===")
    m1 = {(p[1], p[2]): p for p in main_d.get("ITEM1", [])}
    t1 = {(p[1], p[2]): p for p in trial.get("ITEM1", [])}
    for (name, route), tp in t1.items():
        if route != "new":
            continue
        mp = m1[(name, route)]
        print(f"{name:32s} | trial miss={tp[4]} | main miss={mp[4]}")
        print(f"   main : {mp[5].split('rawC=')[1]}")
        print(f"   trial: {tp[5].split('rawC=')[1]}")
    # Check all routes max miss on trial
    max_miss = 0.0
    for (name, route), tp in t1.items():
        nums = [float(x) for x in tp[4].replace("miss=(", "").replace(")", "").split(",")]
        max_miss = max(max_miss, max(nums))
    print(f"ITEM1 trial max miss across all {len(t1)} case-routes: {max_miss:.4f} steps")

    # 2. ITEM 3A (20 non-Sweep finishes: digit-for-digit check)
    print("\n=== ITEM 3A SUMMARY (20 non-Sweep finishes x 2 routes = 40) ===")
    m3a = {(p[1], p[2]): p for p in main_d.get("ITEM3A", [])}
    t3a = {(p[1], p[2]): p for p in trial.get("ITEM3A", [])}
    diffs = 0
    for k, tp in t3a.items():
        mp = m3a[k]
        if tp != mp:
            diffs += 1
            print(f"DIFF {k}:\n  main : {mp}\n  trial: {tp}")
    print(f"ITEM3A checked {len(t3a)} readings ({len(t3a)//2} distinct non-Sweep finishes): {diffs} diffs")

    # 3. ITEM 3B (10 bent Sweep finishes)
    print("\n=== ITEM 3B SUMMARY (10 bent Sweep finishes x 3 routes = 30) ===")
    max_3b = 0.0
    for tp in trial.get("ITEM3B", []):
        nums = [float(x) for x in tp[4].replace("miss=(", "").replace(")", "").split(",")]
        max_3b = max(max_3b, max(nums))
        if tp[2] == "new":
            print(f"{tp[1]:24s} | {tp[4]} | {tp[3]}")
    print(f"ITEM3B max miss across all {len(trial.get('ITEM3B', []))} route-evals: {max_3b:.4f} steps")

    # 4. ITEM 4A (6 coarsened cases)
    print("\n=== ITEM 4A SUMMARY (6 coarsened cases) ===")
    m4a = {p[1]: p for p in main_d.get("ITEM4A", [])}
    for tp in trial.get("ITEM4A", []):
        mp = m4a[tp[1]]
        print(f"{tp[1]:34s}")
        print(f"  main : {mp[2].split('rawC=')[1]}")
        print(f"  trial: {tp[2].split('rawC=')[1]}")

    # 5. ITEM 4B (All 7 tracked .solid parts + v0.10 handles)
    print("\n=== ITEM 4B SUMMARY (Tracked parts & v0.10 handles: diffs in written figures) ===")
    m4b = {p[1]: p for p in main_d.get("ITEM4B", [])}
    for tp in trial.get("ITEM4B", []):
        mp = m4b[tp[1]]
        if tp[3] != mp[3]:
            print(f"WRITTEN DIFF {tp[1]}:\n  main : {mp[3]}\n  trial: {tp[3]}")
        else:
            print(f"SAME WRITTEN {tp[1]}: {tp[3]}")

    # 6. ITEM 5B (All 30 Fillets: main vs trial vs hand from round3b_finish.tsv)
    print("\n=== ITEM 5B SUMMARY (All 30 Fillets: does trial worsen ANY?) ===")
    # Load hand figures from round3b_finish.tsv (unique by id, route=new)
    hand5 = {}
    with (NOTES / "tables/round3b_finish.tsv").open() as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["route"] == "new":
                idx = int(r["id"])
                cstr = r["hand_centre"].strip("()")
                cx, cy, cz = [float(x) for x in cstr.split(",")]
                hand5[idx] = (float(r["hand_volume"]), float(r["hand_area"]), (cx, cy, cz), r["cohort"])

    m5 = {int(p[1].lstrip("#")): p for p in main_d.get("ITEM5", [])}
    t5 = {int(p[1].lstrip("#")): p for p in trial.get("ITEM5", [])}
    worsened = []
    for idx in sorted(t5):
        hv, ha, hc, cohort = hand5[idx]
        def parse_vac(s):
            mv = re.search(r"V\[val=([^\s]+) err=([^\s]+) step=([^\s]+) shown=([^\]]+)\]", s)
            ma = re.search(r"A\[val=([^\s]+) err=([^\s]+) step=([^\s]+) shown=([^\]]+)\]", s)
            mc = re.search(r"C\[val=\(([^,]+),([^,]+),([^)]+)\) err=([^\s]+) step=([^\s]+) shown=\(([^,]+),([^,]+),([^)]+)\)\]", s)
            v_miss = abs(float(mv.group(4)) - hv) / float(mv.group(3))
            a_miss = abs(float(ma.group(4)) - ha) / float(ma.group(3))
            c_miss = max(abs(float(mc.group(6+k)) - hc[k]) / float(mc.group(5)) for k in range(3))
            return (v_miss, a_miss, c_miss, mv.group(4), mv.group(3), ma.group(4), ma.group(3), (mc.group(6), mc.group(7), mc.group(8)), mc.group(5))
        mv = parse_vac(m5[idx][6])
        tv = parse_vac(t5[idx][6])
        m_ok = (mv[0] <= 1.0 + 1e-9, mv[1] <= 1.0 + 1e-9, mv[2] <= 1.0 + 1e-9)
        t_ok = (tv[0] <= 1.0 + 1e-9, tv[1] <= 1.0 + 1e-9, tv[2] <= 1.0 + 1e-9)
        reg = [q for q, mo, to in zip(("V", "A", "C"), m_ok, t_ok) if mo and not to]
        imp = [q for q, mo, to in zip(("V", "A", "C"), m_ok, t_ok) if (not mo) and to]
        if reg:
            worsened.append((idx, reg, mv[:3], tv[:3]))
        print(f"#{idx:02d} ({cohort:12s}) {t5[idx][3]:36s} | main miss=({mv[0]:.2f},{mv[1]:.2f},{mv[2]:.2f}) | trial miss=({tv[0]:.2f},{tv[1]:.2f},{tv[2]:.2f}) | reg={reg} imp={imp}")
    print(f"ITEM5B worsened on trial vs main: {len(worsened)} -> {worsened}")

    # 7. ITEM 5C (8 partial fillets rim setback)
    print("\n=== ITEM 5C SUMMARY (8 partial Fillets rim setback) ===")
    for p in trial.get("ITEM5C", []):
        print(" | ".join(p))

    # 8. ITEM 7
    print("\n=== ITEM 7 SUMMARY ===")
    for sec in ("ITEM7_UNDER2", "ITEM7_CHAIN30", "ITEM7_TUBE", "ITEM7_HOLE", "ITEM7_NONTANG"):
        print(f"--- {sec} ---")
        mm = {p[1]: p for p in main_d.get(sec, [])}
        for tp in trial.get(sec, []):
            mp = mm.get(tp[1])
            if sec == "ITEM7_NONTANG":
                print(f"  {tp[1]:28s} | main={mp[2]} ({mp[3][:80]}) | trial={tp[2]} ({tp[3][:80]})")
            else:
                print(f"  {tp[1]:34s} | main {mp[4]} | trial {tp[4]}")

if __name__ == "__main__":
    main()
