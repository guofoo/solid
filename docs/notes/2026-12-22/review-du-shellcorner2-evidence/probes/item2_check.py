#!/usr/bin/env python3
"""Compare independent hand math against trial and main builds for Item 2 (30 rows)."""
import sys

def read_tsv(path):
    with open(path) as f:
        hdr = f.readline().rstrip('\n').split('\t')
        out = {}
        for line in f:
            cols = line.rstrip('\n').split('\t')
            if not cols or not cols[0]:
                continue
            d = dict(zip(hdr, cols))
            out[cols[0]] = d
        return out

base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du"
hand = read_tsv(f"{base}/item2-hand.tsv")
trial = read_tsv(f"{base}/item2-trial.tsv")
main = read_tsv(f"{base}/item2-main.tsv")
eng_head = read_tsv(f"{base}/notes/shellcorner1-stage2-evidence/head.tsv")
eng_main = read_tsv(f"{base}/notes/shellcorner1-stage2-evidence/main.tsv")

def classify(vol_str, sh, ro, tol=5e-4):
    if not vol_str:
        return "none"
    v = float(vol_str)
    ns = abs(v - sh) <= tol
    nr = abs(v - ro) <= tol
    if ns and nr: return "SR"
    if ns: return "S"
    if nr: return "R"
    return "-"

print("key\tmain_st\tmain_cls\tmain_err\tmain_step\tmain_ok\ttrial_st\ttrial_cls\ttrial_err\ttrial_step\ttrial_ok\thand_vs_eng_sh\thand_vs_eng_ro")
bad = []
max_hand_diff_sh = 0.0
max_hand_diff_ro = 0.0
max_written_ratio_trial = 0.0
max_written_ratio_main = 0.0

for k, h in hand.items():
    sh = float(h["sharp_hand"])
    ro = float(h["rolled_hand"])
    m = main[k]
    t = trial[k]
    eh = eng_head[k]
    em = eng_main[k]
    d_eh_sh = abs(sh - float(eh["sharp"]))
    d_eh_ro = abs(ro - float(eh["rolled"]))
    max_hand_diff_sh = max(max_hand_diff_sh, d_eh_sh)
    max_hand_diff_ro = max(max_hand_diff_ro, d_eh_ro)

    def check_side(row, label):
        st = row["exact"]
        if st == "refused":
            return st, "refused", "-", "-", "ok"
        raw = float(row["raw_vol"])
        shown = float(row["shown_vol"])
        step = float(row["vol_step"])
        # Written figure as Properties displays it (rounded to step)
        written = round(shown / step) * step
        cls = classify(row["raw_vol"], sh, ro) if st == "exact" else "approx"
        # Pick the hand target of the body it built
        if st == "exact":
            target = sh if cls in ("S", "SR") else (ro if cls == "R" else (sh if abs(raw - sh) < abs(raw - ro) else ro))
            err_written = abs(written - target)
            err_raw = abs(raw - target)
            ok = err_written <= step and abs(shown - target) <= step
            if not ok or cls == "-":
                bad.append((k, label, st, cls, raw, shown, written, target, step, err_written))
            return st, cls, f"{err_raw:.3e}/{err_written:.3e}", f"{step:g}", "OK" if ok else "OUTSIDE_STEP"
        else:
            # Approximate: check against both sharp and rolled (the nearer body)
            target = sh if abs(shown - sh) < abs(shown - ro) else ro
            err_written = abs(written - target)
            ok = err_written <= step
            return st, cls, f"{err_written:.3e}", f"{step:g}", "OK" if ok else "OUTSIDE_STEP"

    mst, mcls, merr, mstep, mok = check_side(m, "main")
    tst, tcls, terr, tstep, tok = check_side(t, "trial")
    print(f"{k}\t{mst}\t{mcls}\t{merr}\t{mstep}\t{mok}\t{tst}\t{tcls}\t{terr}\t{tstep}\t{tok}\t{d_eh_sh:.2e}\t{d_eh_ro:.2e}")

print()
print(f"Max |my_hand - eng_hand|: sharp={max_hand_diff_sh:.3e}, rolled={max_hand_diff_ro:.3e}")
print(f"Outside-step / unclassified exact rows: {len(bad)}")
for b in bad:
    print("  BAD:", b)
