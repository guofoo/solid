#!/usr/bin/env python3
"""Replay short-arc findings and end-feature checks in hidden windows of main and trial."""
import json
import os
import re
import subprocess
import time
from pathlib import Path

BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co")
TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewL")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewLm")
LOGS = BASE / "window_logs2"
DATA = BASE / "data2"
LOCKS = BASE / "locks2"
for d in (LOGS, DATA, LOCKS):
    d.mkdir(parents=True, exist_ok=True)
HANG_SECONDS = int((TRIAL_ROOT / "tools/gate/hang-seconds").read_text().strip())

def collect_texts(tree):
    out = []
    for t in tree.get("trees", []):
        for n in t.get("nodes", []):
            role = n.get("role", "")
            for k in ("name", "text", "value"):
                v = n.get(k, "")
                if isinstance(v, str) and v:
                    out.append((role, k, v))
    return out

def run_window(root: Path, build_tag: str, doc_path: Path, target_name: str):
    app = root / "target/release/solid"
    remote = root / "target/release/solid-remote"
    tag = f"{build_tag}_{doc_path.stem.replace('.', '_')}"
    log_path = LOGS / f"{tag}.log"
    data_dir = DATA / tag
    lock_dir = LOCKS / tag
    data_dir.mkdir(parents=True, exist_ok=True)
    lock_dir.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    env["MAKEPAD_HIDE_WINDOWS"] = "1"
    env["SOLID_DATA_DIR"] = str(data_dir)
    env["SOLID_LOCK_DIR"] = str(lock_dir)
    env.pop("SOLID_ENGINE", None)
    with log_path.open("w") as sink:
        proc = subprocess.Popen([str(app), "--remote", str(doc_path)], env=env, stdout=sink, stderr=sink)
        pid = None
        try:
            deadline = time.monotonic() + HANG_SECONDS
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError(f"{tag} exited early: {log_path.read_text()[-600:]}")
                m = re.search(r"\[makepad-remote\] pid=(\d+)", log_path.read_text())
                if m:
                    pid = m.group(1)
                    r = subprocess.run([str(remote), pid, "ui"], capture_output=True, text=True)
                    if r.returncode == 0 and f'button "{target_name}"' in r.stdout:
                        break
                time.sleep(0.1)
            else:
                raise RuntimeError(f"Timeout waiting for {tag}")
            act = subprocess.run([str(remote), pid, "ui", "act", f'q=role=button name="{target_name}"', "press", "wait=1"], capture_output=True, text=True)
            assert "handled:" in act.stdout, (tag, act.stdout)
            deadline = time.monotonic() + HANG_SECONDS
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError(f"{tag} exited while waiting")
                r = subprocess.run([str(remote), pid, "ui", "json=1"], capture_output=True, text=True)
                if r.returncode == 0:
                    try:
                        tree = json.loads(r.stdout)
                    except json.JSONDecodeError:
                        time.sleep(0.1)
                        continue
                    texts = collect_texts(tree)
                    vals = [v for _, _, v in texts]
                    if any("mm3" in v for v in vals) and any("mm2, centre (" in v for v in vals) and not any("checking exact geometry" in v for v in vals):
                        seen, out = set(), []
                        for role, k, v in texts:
                            if role == "static_text" and k == "text" and any(tok in v for tok in ("mm3", "mm2", "centre (")):
                                if v not in seen:
                                    seen.add(v)
                                    out.append(v)
                        return out
                time.sleep(0.1)
            raise RuntimeError(f"Timeout waiting for mass properties on {tag}")
        finally:
            if proc.poll() is None and pid is not None:
                subprocess.run([str(remote), pid, "quit"], capture_output=True, text=True)
                end = time.monotonic() + HANG_SECONDS
                while proc.poll() is None and time.monotonic() < end:
                    time.sleep(0.1)
            if proc.poll() is None:
                raise RuntimeError(f"{tag} did not quit via remote quit")

cases = [
    ("arc_5deg_R30_round_0.5", BASE / "finding_parts/arc_5deg_R30_round_0.5.solid.unchecked", "Sweep 1"),
    ("arc_6deg_R5_round_0.5", BASE / "finding_parts/arc_6deg_R5_round_0.5.solid.unchecked", "Sweep 1"),
    ("arc_3deg_R200_round_0.5", BASE / "finding_parts/arc_3deg_R200_round_0.5.solid.unchecked", "Sweep 1"),
    ("arc_6deg_R100_round_0.1", BASE / "finding_parts/arc_6deg_R100_round_0.1.solid.unchecked", "Sweep 1"),
    ("arc_9deg_R15_square_0.5", BASE / "finding_parts/arc_9deg_R15_square_0.5.solid.unchecked", "Sweep 1"),
    ("chain_15x6deg_R5_round_0.5", BASE / "finding_parts/chain_15x6deg_R5_round_0.5.solid.unchecked", "Sweep 1"),
    ("R30_sq20_end_fillet", BASE / "end_docs/R30_sq20_end_fillet.solid.unchecked", "Fillet 1"),
    ("R30_sq20_end_chamfer", BASE / "end_docs/R30_sq20_end_chamfer.solid.unchecked", "Chamfer 1"),
    ("R30_sq20_end_boss", BASE / "end_docs/R30_sq20_end_boss.solid.unchecked", "Extrude 1"),
]

for label, path, target in cases:
    for tag, root in [("main", MAIN_ROOT), ("trial", TRIAL_ROOT)]:
        lines = run_window(root, tag, path, target)
        print(f"{label:28s} [{tag:5s}] | " + " || ".join(lines))
print("DONE replay_findings_and_ends.py")
