"""Run a named set of cargo test filters (item9 or guards25) and print per-filter counts."""
import json
import os
import re
import subprocess
import sys

TREE = "/Users/edwardtan/git/solid-new/.worktrees/new/trialC"
ROOT = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc"
LOG = os.path.join(ROOT, "runs_r3.log")
GUARDS_FILE = os.path.join(ROOT, "notes/app-source-guards.txt")

ITEM9_FILTERS = [
    "visit::tests::",
    "tests::focus_held::",
    "field_choices::",
    "refresh::tests::field_numbers::",
    "dimension_edit::",
    "edit_gate::",
    "commands::tests::",
    "inspect_view::tests::",
    "tree_menu::tests::",
    "dimensions::",
]


def now_str():
    return subprocess.run(["date", "+%Y-%m-%d %H:%M:%S %Z"], capture_output=True, text=True).stdout.strip()


def main():
    which = sys.argv[1]
    ps_count = sys.argv[2]
    if which == "item9":
        filters = ITEM9_FILTERS
    elif which == "guards25":
        with open(GUARDS_FILE) as f:
            filters = [line.strip() for line in f if line.strip() and not line.strip().startswith("#")]
        assert len(filters) == 25
    else:
        raise SystemExit(f"unknown set: {which}")

    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = "4"
    env["RUST_TEST_THREADS"] = "4"
    cmd = ["cargo", "test", "--release", "--offline", "-p", "solid", "--bin", "solid", "--"] + filters
    start = now_str()
    with open(LOG, "a") as f:
        f.write(f"=== RUN: r3_{which} | start={start} | ps={ps_count} ===\nCMD: CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 {' '.join(cmd)}\n")
    proc = subprocess.run(cmd, cwd=TREE, env=env, capture_output=True, text=True)
    end = now_str()
    with open(LOG, "a") as f:
        f.write(f"=== END: r3_{which} | end={end} | exit={proc.returncode} ===\n")
    out = proc.stdout + "\n" + proc.stderr
    log_path = os.path.join(ROOT, f"r3_run_{which}.log")
    with open(log_path, "w") as f:
        f.write(out)

    results = []
    for line in out.splitlines():
        m = re.match(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", line)
        if m:
            results.append((m.group(1), m.group(2)))
    per_filter = {}
    for flt in filters:
        matched = [(name, st) for name, st in results if flt in name]
        per_filter[flt] = {
            "total": len(matched),
            "passed": sum(1 for _, st in matched if st == "ok"),
            "ignored": sum(1 for _, st in matched if st == "ignored"),
            "failed": [name for name, st in matched if st == "FAILED"],
        }
    summary = [l for l in out.splitlines() if l.startswith("test result:")]
    summary_line = summary[-1] if summary else ""
    data = {
        "which": which, "start": start, "end": end, "ps": ps_count,
        "exit": proc.returncode, "summary": summary_line,
        "total_parsed": len(results), "per_filter": per_filter, "log": log_path,
    }
    with open(os.path.join(ROOT, f"r3_run_{which}.json"), "w") as f:
        json.dump(data, f, indent=2)
    print(f"RUN {which}: start={start} end={end} ps={ps_count} exit={proc.returncode}")
    print(f"SUMMARY: {summary_line}")
    for flt in filters:
        d = per_filter[flt]
        print(f"  {flt:78s} pass={d['passed']} ign={d['ignored']} fail={len(d['failed'])} {d['failed']}")
    sys.exit(proc.returncode)


if __name__ == "__main__":
    main()
