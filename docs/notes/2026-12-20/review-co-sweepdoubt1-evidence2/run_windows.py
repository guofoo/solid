#!/usr/bin/env python3
"""Hidden-window checks for Review CO second read (Items 1, 4, 5a, 8)."""
import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

SECOND = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/second")
TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewL")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewLm")
PROBE_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewLp")

LOGS = SECOND / "wlogs"
DATA = SECOND / "wdata"
LOCKS = SECOND / "wlocks"
WRUN = SECOND / "wrun"
for d in (LOGS, DATA, LOCKS, WRUN):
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

def extract_summary(texts):
    measure_lines = []
    status_lines = []
    seen = set()
    for role, k, v in texts:
        if role == "static_text" and k == "text":
            if v in seen:
                continue
            seen.add(v)
            if any(tok in v for tok in ("mm3", "mm2", "centre (")):
                measure_lines.append(v)
            elif any(tok in v.lower() for tok in ("did not change", "fillet", "chamfer", "shell", "failed", "cannot", "error", "built", "approximate", "sweep", "no body", "refused", "warning")):
                status_lines.append(v)
    return measure_lines, status_lines

def run_window(root: Path, build_tag: str, src_path: Path, target_name: str, allow_refusal: bool = False):
    app = root / "target/release/solid"
    remote = root / "target/release/solid-remote"
    tag = f"{build_tag}_{src_path.stem.replace('.', '_')}"
    log_path = LOGS / f"{tag}.log"
    data_dir = DATA / tag
    lock_dir = LOCKS / tag
    run_doc = WRUN / f"{tag}.solid.unchecked"
    data_dir.mkdir(parents=True, exist_ok=True)
    lock_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src_path, run_doc)

    env = dict(os.environ)
    env["MAKEPAD_HIDE_WINDOWS"] = "1"
    env["SOLID_DATA_DIR"] = str(data_dir)
    env["SOLID_LOCK_DIR"] = str(lock_dir)
    env.pop("SOLID_ENGINE", None)

    pid = None
    rc = None
    with log_path.open("w") as sink:
        proc = subprocess.Popen([str(app), "--remote", str(run_doc)], env=env, stdout=sink, stderr=sink)
        try:
            # Wait for remote endpoint and target row in object list
            deadline = time.monotonic() + HANG_SECONDS
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError(f"{tag} exited early ({proc.returncode}): {log_path.read_text()[-600:]}")
                m = re.search(r"\[makepad-remote\] pid=(\d+)", log_path.read_text())
                if m:
                    pid = m.group(1)
                    r = subprocess.run([str(remote), pid, "ui", "json=1"], capture_output=True, text=True)
                    if r.returncode == 0:
                        try:
                            tree = json.loads(r.stdout)
                            texts = collect_texts(tree)
                            # Button name could be exact target_name or e.g. "! Fillet 1"
                            if any(role == "button" and k == "name" and target_name in v for role, k, v in texts):
                                break
                        except json.JSONDecodeError:
                            pass
                time.sleep(0.1)
            else:
                raise RuntimeError(f"Timeout waiting for UI button {target_name} on {tag}")

            # Find exact button name (in case a failed feature has a prefix/suffix)
            r = subprocess.run([str(remote), pid, "ui", "json=1"], capture_output=True, text=True)
            tree = json.loads(r.stdout)
            texts = collect_texts(tree)
            btn_name = target_name
            for role, k, v in texts:
                if role == "button" and k == "name" and target_name in v:
                    btn_name = v
                    break

            act = subprocess.run(
                [str(remote), pid, "ui", "act", f'q=role=button name="{btn_name}"', "press", "wait=1"],
                capture_output=True, text=True
            )
            assert "handled:" in act.stdout, (tag, btn_name, act.stdout)

            deadline = time.monotonic() + HANG_SECONDS
            stable_refusal_ticks = 0
            last_snapshot = None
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
                    busy = any(tok in v.lower() for v in vals for tok in ("checking exact geometry", "building"))
                    has_measures = any("mm3" in v for v in vals) and any("mm2, centre (" in v for v in vals)
                    has_refusal = any("did not change" in v.lower() or "could not" in v.lower() or "failed" in v.lower() for v in vals)
                    if has_measures and not busy:
                        m_lines, s_lines = extract_summary(texts)
                        return {"tag": tag, "pid": pid, "btn": btn_name, "kind": "built", "measures": m_lines, "status": s_lines}
                    if allow_refusal and has_refusal and not busy:
                        m_lines, s_lines = extract_summary(texts)
                        snap = (tuple(m_lines), tuple(s_lines))
                        if snap == last_snapshot:
                            stable_refusal_ticks += 1
                        else:
                            stable_refusal_ticks = 0
                            last_snapshot = snap
                        if stable_refusal_ticks >= 3:
                            all_static = [v for role, k, v in texts if role == "static_text" and k == "text"]
                            return {"tag": tag, "pid": pid, "btn": btn_name, "kind": "refused", "measures": m_lines, "status": s_lines, "all_static": all_static}
                time.sleep(0.15)
            # Dump static texts on timeout for debugging
            all_static = [v for role, k, v in texts if role == "static_text" and k == "text"]
            raise RuntimeError(f"Timeout waiting for result on {tag}; static={all_static}")
        finally:
            if proc.poll() is None and pid is not None:
                subprocess.run([str(remote), pid, "quit"], capture_output=True, text=True)
                end = time.monotonic() + HANG_SECONDS
                while proc.poll() is None and time.monotonic() < end:
                    time.sleep(0.1)
            rc = proc.poll()
            if rc is None:
                raise RuntimeError(f"{tag} (pid={pid}) did not quit via remote quit")

def main():
    results = []
    # Item 1: 10 cases (F1 + 7 short arcs + 15x6 chain + 18x5 chain) on main and trial
    item1 = [
        ("item1_F1_6deg_R100_round_0.1", "Sweep 1"),
        ("item1_F2_5deg_R30_round_0.5", "Sweep 1"),
        ("item1_F2_6deg_R5_round_0.5", "Sweep 1"),
        ("item1_F2_3deg_R200_round_0.5", "Sweep 1"),
        ("item1_F2_4deg_R100_round_0.3", "Sweep 1"),
        ("item1_F2_5deg_R15_round_0.3", "Sweep 1"),
        ("item1_F2_9deg_R15_square_0.5", "Sweep 1"),
        ("item1_F2_2deg_R30_square_0.3", "Sweep 1"),
        ("item1_F2_chain_15x6deg_R5_round_0.5", "Sweep 1"),
        ("item1_F2_chain_18x5deg_R30_sq_0.333", "Sweep 1"),
    ]
    print("=== ITEM 1 WINDOWS ===")
    for stem, target in item1:
        p = SECOND / "parts" / f"{stem}.solid.unchecked"
        for btag, root in [("main", MAIN_ROOT), ("trial", TRIAL_ROOT)]:
            res = run_window(root, btag, p, target, allow_refusal=False)
            results.append(res)
            print(f"{stem:38s} [{btag:5s}] pid={res['pid']} | {' || '.join(res['measures'])}")

    # Item 4: 6 coarsened cases on main and trial
    item4 = [
        ("item4_90_R5_round_end_chamfer", "Chamfer 1"),
        ("item4_90_R30_round_end_chamfer", "Chamfer 1"),
        ("item4_90_R30_round_end_fillet", "Fillet 1"),
        ("item4_90_R30_tube_end_fillet", "Fillet 1"),
        ("item4_closed_R30_square_wall_chamfer", "Chamfer 1"),
        ("item4_LAL_R30_round_shell", "Shell 1"),
    ]
    print("\n=== ITEM 4 WINDOWS ===")
    for stem, target in item4:
        p = SECOND / "parts" / f"{stem}.solid.unchecked"
        for btag, root in [("main", MAIN_ROOT), ("trial", TRIAL_ROOT)]:
            res = run_window(root, btag, p, target, allow_refusal=False)
            results.append(res)
            print(f"{stem:38s} [{btag:5s}] pid={res['pid']} | {' || '.join(res['measures'])}")

    # Item 5a: 3 unchanged + 3 partial on main, trial, AND probe
    item5 = [
        ("item5_06_stock_4deg_R5_round_0.3", "Fillet 1"),
        ("item5_11_stock_9deg_R5_round_0.1", "Fillet 1"),
        ("item5_14_stock_14deg_R5_round_0.5", "Fillet 1"),
        ("item5_02_partial_1deg_R30_round_0.3", "Fillet 1"),
        ("item5_10_partial_8deg_R5_tube_0.5", "Fillet 1"),
        ("item5_12_partial_9deg_R5_round_0.1", "Fillet 1"),
    ]
    print("\n=== ITEM 5A WINDOWS ===")
    for stem, target in item5:
        p = SECOND / "parts" / f"{stem}.solid.unchecked"
        for btag, root in [("main", MAIN_ROOT), ("trial", TRIAL_ROOT), ("probe", PROBE_ROOT)]:
            res = run_window(root, btag, p, target, allow_refusal=(btag == "probe"))
            results.append(res)
            summary = " || ".join(res["measures"]) if res["measures"] else " || ".join(res["status"])
            print(f"{stem:38s} [{btag:5s}] pid={res['pid']} ({res['kind']}, btn={res['btn']}) | {summary}")

    (SECOND / "windows_results.json").write_text(json.dumps(results, indent=2))
    print(f"\nDONE: {len(results)} windows opened and cleanly quit.")

if __name__ == "__main__":
    main()
