#!/usr/bin/env python3
"""Classify and compare Item 2 tables between main and trial."""
import csv
from collections import Counter, defaultdict
from pathlib import Path

import sys
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr")
MINE = Path(sys.argv[1])

def load(path):
    rows = {}
    with path.open() as f:
        r = csv.DictReader(f, delimiter="\t")
        for row in r:
            k = (row["seed"], row["repeat"], row["gap"], row["stock"], row["reader"], row["slot"], row["state"])
            rows[k] = row
    return rows

MAIN_WORDS_PHRASES = (
    "is gone.",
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

def classify(row):
    st = row["status"]
    info = row["info"]
    if st == "AT":
        return "AT"
    if st == "OFF":
        return "ELSEWHERE"
    if st == "FAIL":
        if any(p in info for p in MAIN_WORDS_PHRASES):
            return "MAIN_WORDS"
        return "OTHER"
    return "OTHER"

main = load(BASE / "item2-main.tsv")
trial = load(MINE)
assert set(main.keys()) == set(trial.keys()), (len(main), len(trial))

for group_name, pred in [("Separate at made (gap > 0)", lambda k: float(k[2]) > 0),
                         ("Joined at made (gap < 0)", lambda k: float(k[2]) < 0)]:
    print(f"\n=== {group_name} ===")
    cm, ct = Counter(), Counter()
    lost = []
    elsewhere_trial = []
    other_trial = Counter()
    other_main = Counter()
    for k in sorted(main.keys()):
        if not pred(k):
            continue
        rm, rt = main[k], trial[k]
        sm, st = classify(rm), classify(rt)
        cm[sm] += 1
        ct[st] += 1
        if sm == "AT" and st != "AT":
            lost.append((k, rm, rt, st))
        if st == "ELSEWHERE":
            elsewhere_trial.append((k, rm, rt))
        if st == "OTHER":
            other_trial[(rt["status"], rt["info"][:80])] += 1
        if sm == "OTHER":
            other_main[(rm["status"], rm["info"][:80])] += 1
    print(f"main:  AT={cm['AT']}  MAIN_WORDS={cm['MAIN_WORDS']}  OTHER={cm['OTHER']}  ELSEWHERE={cm['ELSEWHERE']}  total={sum(cm.values())}")
    print(f"trial: AT={ct['AT']}  MAIN_WORDS={ct['MAIN_WORDS']}  OTHER={ct['OTHER']}  ELSEWHERE={ct['ELSEWHERE']}  total={sum(ct.values())}")
    print(f"LOST FROM MAIN (main=AT, trial!=AT): {len(lost)}")
    for k, rm, rt, st in lost[:40]:
        print(f"  LOST {k}: main=({rm['actual']}) trial={rt['status']}/{st} ({rt['actual']}) info={rt['info']}")
    if len(lost) > 40:
        print(f"  ... ({len(lost) - 40} more)")
        by_grp = Counter((k[0], k[1], k[2], k[3], k[4], k[5], rt["status"], rt["info"][:60]) for k, _, rt, _ in lost)
        for g, n in by_grp.most_common(30):
            print(f"    group {n}x {g}")
    print(f"TRIAL ELSEWHERE: {len(elsewhere_trial)}")
    if elsewhere_trial:
        by_grp = Counter((k[0], k[1], k[2], k[3], k[4], k[5], k[6]) for k, _, _ in elsewhere_trial)
        for k, rm, rt in elsewhere_trial[:30]:
            print(f"  ELSE {k}: main={rm['status']}({rm['actual']}) trial=OFF({rt['actual']}) exp=({rt['expected']}) err={rt['err']} dv={rt['dv']} info={rt['info']}")
        if len(elsewhere_trial) > 30:
            by_short = Counter((k[0], k[1], k[2], k[3], k[4]) for k, _, _ in elsewhere_trial)
            for g, n in by_short.most_common(20):
                print(f"    else-group {n}x {g}")
    if other_trial:
        print("TRIAL OTHER breakdown:")
        for g, n in other_trial.most_common(15):
            print(f"  {n}x {g}")
    if other_main:
        print("MAIN OTHER breakdown:")
        for g, n in other_main.most_common(15):
            print(f"  {n}x {g}")
