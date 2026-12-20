import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

root = Path(sys.argv[1]).resolve()
report = Path(sys.argv[2]).resolve()
src_file = Path(sys.argv[3]).resolve()
out_file = Path(sys.argv[4]).resolve()
prefix = sys.argv[5]
app = root / "target/release/solid"
remote = app.with_name("solid-remote")
hang = int((root / "tools/gate/hang-seconds").read_text().strip())

BTN = re.compile(r'button "([^"]*)"')
TXT = re.compile(r'static_text "([^"]*)"')

def run_remote(pid, *args):
    return subprocess.run(
        [str(remote), str(pid), *args],
        text=True,
        capture_output=True,
        timeout=hang,
    )

def wait_for(fn, pred, desc):
    deadline = time.monotonic() + hang
    last = None
    while True:
        last = fn()
        if pred(last):
            return last
        if time.monotonic() >= deadline:
            raise AssertionError(f"timeout waiting for {desc}: {last}")
        time.sleep(0.06)

def tree_and_status(pid):
    r = run_remote(pid, "ui")
    r.check_returncode()
    out = r.stdout
    btns = BTN.findall(out)
    txts = TXT.findall(out)
    sk_rows = [b for b in btns if b.startswith("Sketch 1")]
    fil_rows = [b for b in btns if b.startswith("Fillet 1")]
    return sk_rows, fil_rows, txts

rows_log = []

for trial in range(1, 4):
    tdir = report / f"{prefix}_trial_{trial}"
    if tdir.exists():
        shutil.rmtree(tdir)
    tdir.mkdir(parents=True)
    data_dir = tdir / "data"
    lock_dir = tdir / "locks"
    data_dir.mkdir()
    lock_dir.mkdir()
    part_copy = tdir / src_file.name
    shutil.copy2(src_file, part_copy)

    env = dict(
        os.environ,
        MAKEPAD_HIDE_WINDOWS="1",
        MAKEPAD_WINDOW="1320x900@1",
        SOLID_DATA_DIR=str(data_dir),
        SOLID_LOCK_DIR=str(lock_dir),
    )
    log_path = tdir / "app.log"
    with log_path.open("w") as sink:
        proc = subprocess.Popen(
            [str(app), "--remote", str(part_copy)],
            env=env,
            stdout=sink,
            stderr=sink,
        )
        try:
            def ready():
                if proc.poll() is not None:
                    raise AssertionError(f"trial {trial} exited during launch with {proc.poll()}")
                return run_remote(proc.pid, "ui")
            wait_for(
                ready,
                lambda res: res.returncode == 0 and "3D view" in res.stdout,
                f"trial {trial} ready",
            )
            def settled(state):
                sk_r, fil_r, txts = state
                joined = " | ".join(sk_r + fil_r + txts)
                return (
                    any("Fillet 1 (failed)" in s for s in fil_r)
                    and any("(failed)" in s or "(waiting" in s for s in sk_r)
                    and "checking" not in joined.lower()
                    and "building" not in joined.lower()
                )
            sk_r, fil_r, txts = wait_for(
                lambda: tree_and_status(proc.pid),
                settled,
                f"trial {trial} settled",
            )
            time.sleep(0.15)
            sk_r, fil_r, txts = wait_for(
                lambda: tree_and_status(proc.pid),
                settled,
                f"trial {trial} settled2",
            )
            sk_name = sk_r[0]
            act = run_remote(proc.pid, "ui", "act", f'q=role=button name="{sk_name}"', "press", "wait=1")
            act.check_returncode()
            sk_r2, fil_r2, txts2 = tree_and_status(proc.pid)
            sel_texts = [t for t in txts2 if "Sketch 1" in t or "Fillet 1" in t or "is gone" in t or "waits for" in t]

            # Press Edit Sketch
            edit = run_remote(proc.pid, "ui", "act", 'q=role=button name="Edit Sketch"', "press", "wait=1")
            edit.check_returncode()
            def in_editor(state):
                _, _, t = state
                joined = " | ".join(t)
                return "checking support edges" not in joined.lower() and (
                    "Finish Sketch" in run_remote(proc.pid, "ui").stdout
                )
            _, _, txts3 = wait_for(
                lambda: tree_and_status(proc.pid),
                in_editor,
                f"trial {trial} editor",
            )
            edit_bar = [t for t in txts3 if "Pick:" in t or "is gone" in t or "Delete" in t or "Sketch 1" in t or "Use Pick" in t]
            line = f"trial={trial}\trow={sk_r2}\tsentence={' || '.join(sel_texts)}\tedit_bar={' || '.join(edit_bar)}"
            print(line, flush=True)
            rows_log.append(line)
        finally:
            if proc.poll() is None:
                run_remote(proc.pid, "quit")
                proc.wait(timeout=hang)
            assert proc.poll() == 0, f"trial {trial} exit={proc.poll()}"

out_file.write_text("\n".join(rows_log) + "\n")
