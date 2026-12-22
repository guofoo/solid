#!/usr/bin/env python3
"""Build all 56 test binaries in class_binaries.tsv (release, offline, 4 jobs) and record paths."""
import json
import os
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")

bins_by_pkg = {"solid-model": [], "solid-engine": []}
for ln in (OUT_DIR / "class_binaries.tsv").read_text().splitlines()[1:]:
    pkg, b, _ = ln.split("\t")
    bins_by_pkg[pkg].append(b)

env = os.environ.copy()
env["CARGO_BUILD_JOBS"] = "4"
env["RUST_TEST_THREADS"] = "4"

paths = []
for pkg in ["solid-model", "solid-engine"]:
    cmd = ["cargo", "test", "--release", "--offline", "-p", pkg, "--no-run", "--message-format=json"]
    for b in bins_by_pkg[pkg]:
        cmd.extend(["--test", b])
    print(f"Building {len(bins_by_pkg[pkg])} test binaries for {pkg}...", flush=True)
    proc = subprocess.run(cmd, cwd=WORKTREE, env=env, capture_output=True, text=True)
    if proc.returncode != 0:
        print(proc.stderr, flush=True)
        raise SystemExit(proc.returncode)
    found = {}
    for line in proc.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") == "compiler-artifact" and msg.get("executable"):
            target = msg.get("target", {})
            if "test" in target.get("kind", []):
                found[target["name"]] = msg["executable"]
    for b in bins_by_pkg[pkg]:
        if b not in found:
            raise SystemExit(f"Missing executable for {pkg}/{b}")
        paths.append((pkg, b, found[b]))
    print(f"Built {len(found)} binaries for {pkg}.", flush=True)

with (OUT_DIR / "binary_paths.tsv").open("w") as f:
    f.write("package\tbinary\texecutable\n")
    for r in paths:
        f.write("\t".join(r) + "\n")
print(f"Recorded {len(paths)} binary paths.", flush=True)
