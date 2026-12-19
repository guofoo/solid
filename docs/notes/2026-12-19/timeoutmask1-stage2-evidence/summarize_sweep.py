#!/usr/bin/env python3
"""Summarize stage2_sweep.tsv and recheck_shard*.tsv for report2.md."""
import csv
import glob
import os
from collections import defaultdict

BASE = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1"

def summarize_stage2():
    counts = defaultdict(lambda: [0, 0, 0])
    order = []
    with open(os.path.join(BASE, "stage2_sweep.tsv")) as f:
        for row in csv.DictReader(f, delimiter="\t"):
            k = (row["recipe"], row["allowance_kind"])
            if k not in counts:
                order.append(k)
            idx = {"truth": 0, "timeout": 1, "other": 2}[row["verdict"]]
            counts[k][idx] += 1
    print("=== stage2_sweep.tsv (27 recipes x 41 values x 2 allowances) ===")
    tot = [0, 0, 0]
    for rec, al in order:
        c = counts[(rec, al)]
        for i in range(3):
            tot[i] += c[i]
        print(f"| `{rec}` | {al} | {c[0]} | {c[1]} | {c[2]} |")
    print(f"| **Total** | **all** | **{tot[0]}** | **{tot[1]}** | **{tot[2]}** |")

def summarize_recheck():
    counts = defaultdict(lambda: [0, 0, 0])
    order = []
    for p in sorted(glob.glob(os.path.join(BASE, "recheck_shard*.tsv"))):
        with open(p) as f:
            for row in csv.DictReader(f, delimiter="\t"):
                k = row["recipe"]
                if k not in counts:
                    order.append(k)
                idx = {"truth": 0, "timeout": 1, "other": 2}[row["verdict"]]
                counts[k][idx] += 1
    print("\n=== recheck (attempt_exact(..., stop), 27 recipes x 41 values) ===")
    tot = [0, 0, 0]
    for rec in order:
        c = counts[rec]
        for i in range(3):
            tot[i] += c[i]
        print(f"| `{rec}` | {c[0]} | {c[1]} | {c[2]} |")
    print(f"| **Total** | **{tot[0]}** | **{tot[1]}** | **{tot[2]}** |")

if __name__ == "__main__":
    summarize_stage2()
    summarize_recheck()

def render_still_timeout():
    print("\n=== still_timeout_after_a.tsv ===")
    with open(os.path.join(BASE, "still_timeout_after_a.tsv")) as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    print("| Case | Caller in `mesh_engine.rs` | When it happens | `exact_until` outcome | Engine answer | True or masked |")
    print("| --- | --- | --- | --- | --- | --- |")
    for r in rows:
        print(f"| `{r['case']}` | `{r['caller_in_mesh_engine']}` | {r['when_it_happens']} | `{r['exact_until_outcome']}` | `{r['engine_answer']}` | {r['true_or_masked']} |")
