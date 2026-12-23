#!/usr/bin/env python3
import csv, gzip
from collections import Counter
from pathlib import Path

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
)

def load(path):
    rows = {}
    op = gzip.open if str(path).endswith(".gz") else open
    with op(path, "rt") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            k = (row["seed"], row["repeat"], row["gap"], row["stock"], row["reader"], row["slot"], row["state"])
            rows[k] = row
    return rows

def classify(row):
    st, info = row["status"], row["info"]
    if st == "AT":
        return "AT"
    if st == "OFF":
        return "ELSEWHERE"
    if st == "FAIL" and any(p in info for p in MAIN_WORDS_PHRASES):
        return "MAIN_WORDS"
    return "OTHER"

m = load("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/item2-main.tsv")
r6 = load("/private/tmp/claude-501/s/283008210176/scratchpad/agy/copysolo1/notes/review-dr-mirrorfuse1-r6-second-read-evidence/item2-trial-r6.tsv.gz")
s = load("/private/tmp/claude-501/s/283008210176/scratchpad/agy/copysolo1/tables/dr_item2-solo.tsv")
assert set(m) == set(r6) == set(s), (len(m), len(r6), len(s))

for gname, pred in [("Separate at made (gap > 0)", lambda k: float(k[2]) > 0),
                    ("Joined at made (gap < 0)", lambda k: float(k[2]) < 0)]:
    print(f"\n=== {gname} ===")
    for tname, tbl in [("main", m), ("round6", r6), ("trialS", s)]:
        c = Counter(classify(tbl[k]) for k in m if pred(k))
        lost = sum(1 for k in m if pred(k) and classify(m[k]) == "AT" and classify(tbl[k]) != "AT")
        print(f"  {tname:7s}: AT={c['AT']:5d}  MAIN_WORDS={c['MAIN_WORDS']:5d}  OTHER={c['OTHER']:4d}  ELSEWHERE={c['ELSEWHERE']:4d}  LOST={lost}")
    lost_s = [(k, m[k], s[k]) for k in sorted(m) if pred(k) and classify(m[k]) == "AT" and classify(s[k]) != "AT"]
    else_s = [(k, m[k], r6[k], s[k]) for k in sorted(m) if pred(k) and classify(s[k]) == "ELSEWHERE"]
    other_s = Counter((s[k]["status"], s[k]["info"][:80]) for k in m if pred(k) and classify(s[k]) == "OTHER")
    gain_over_r6 = Counter((k[0], k[1], k[3], k[4], k[5]) for k in m if pred(k) and classify(s[k]) == "AT" and classify(r6[k]) != "AT")
    loss_vs_r6 = Counter((k[0], k[1], k[3], k[4], k[5], s[k]["status"], s[k]["info"][:50]) for k in m if pred(k) and classify(r6[k]) == "AT" and classify(s[k]) != "AT")
    if lost_s:
        print(f"  Trial S LOST FROM MAIN ({len(lost_s)}):")
        for k, rm, rs in lost_s[:25]:
            print(f"    {k}: main=({rm['actual']}) S={rs['status']}({rs['actual']}) info={rs['info']}")
    if else_s:
        diff_from_main = sum(1 for k, rm, rr, rs in else_s if rs["actual"] != rm["actual"])
        print(f"  Trial S ELSEWHERE ({len(else_s)}, differ_from_main={diff_from_main}):")
        by_grp = Counter((k[0], k[1], k[2], k[3], k[4], k[5]) for k, _, _, _ in else_s)
        for g, n in by_grp.most_common(25):
            print(f"    {n:3d}x {g}")
        shown = 0
        for k, rm, rr, rs in else_s:
            if rs["actual"] != rm["actual"] and shown < 15:
                print(f"    DIFF {k}: main={rm['status']}({rm['actual']}) r6={rr['status']}({rr['actual']}) S=OFF({rs['actual']}) exp=({rs['expected']}) err={rs['err']}")
                shown += 1
    if other_s:
        print(f"  Trial S OTHER: {other_s}")
    if gain_over_r6:
        print(f"  Trial S GAIN OVER R6 ({sum(gain_over_r6.values())}): {gain_over_r6.most_common(15)}")
    if loss_vs_r6:
        print(f"  Trial S LOSS VS R6 ({sum(loss_vs_r6.values())}): {loss_vs_r6.most_common(15)}")
