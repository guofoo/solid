#!/usr/bin/env python3
"""Item 11: Engineer's L + far Hole + 2 mm Shell by clicking on both trial and main.
Grabs a bounded sequence of frames while Shell is building (right after pressing Shell
without wait=1), plus final corner & front frames and Properties."""
import json, math, os, re, shutil, subprocess, sys, time
from pathlib import Path

TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm")
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/item11")
STOCK = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/notes/shellcorner1-stage2-evidence/saved/L-far-hole.solid.unchecked")
HANG = int((TRIAL_ROOT / "tools/gate/hang-seconds").read_text().split()[0])

def run_tree(label: str, root: Path):
    out = BASE / label
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True, exist_ok=True)
    for d in ("data", "locks", "build_frames"):
        (out / d).mkdir(exist_ok=True)
    part = out / "part.solid"
    shutil.copyfile(STOCK, part)
    app = root / "target/release/solid"
    remote = root / "target/release/solid-remote"
    log = (out / "app.log").open("w")
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
               SOLID_DATA_DIR=str(out / "data"), SOLID_LOCK_DIR=str(out / "locks"))
    p = subprocess.Popen([str(app), "--remote", str(part)], env=env, stdout=log, stderr=log)
    print(f"\n=== {label} (pid={p.pid}) ===", flush=True)

    def rc(*args):
        r = subprocess.run([str(remote), str(p.pid), *args], text=True, capture_output=True, timeout=HANG)
        r.check_returncode()
        return r.stdout

    def wait(fn, what):
        end = time.monotonic() + HANG
        while time.monotonic() < end:
            v = fn()
            if v:
                return v
            time.sleep(0.08)
        raise AssertionError("waited for " + what)

    def nodes():
        return json.loads(rc("ui", "json=1"))["trees"][0]["nodes"]

    def press(name, wait_flag=1):
        r = rc("ui", "act", f'q=role=button name="{name}"', "press", f"wait={wait_flag}")
        assert "handled:" in r, (name, r)

    def click(x, y):
        for k in ["move", "click"]:
            rc("mouse", "k=" + k, f"x={round(x)}", f"y={round(y)}", "shift=0", "wait=1")

    def screen_front(x_w, y_w, size=(40., 40., 10.), centre=(20., 20., 5.)):
        press("Front")
        press("Fit")
        cv = next(n["bounds"] for n in nodes() if n.get("role") == "canvas")
        x, y, w, h = cv
        half = min(math.atan(math.tan(math.radians(16)) * w / h), math.radians(16))
        scale = h * math.sin(half) / (1.08 * math.tan(math.radians(16)) * math.hypot(*size))
        return x + w / 2 + (x_w - centre[0]) * scale, y + h / 2 - (y_w - centre[1]) * scale

    try:
        wait(lambda: subprocess.run([str(remote), str(p.pid), "ui", "find", "role=canvas"],
                                    capture_output=True, timeout=HANG).stdout.startswith(b"#"), "window")
        press("Select")
        # Pick top face at (5, 35, 10)
        px, py = screen_front(5.0, 35.0)
        click(px, py)
        # Zoom onto the inside corner (20, 20) BEFORE pressing Shell so build frames show the corner large!
        cx, cy = screen_front(20.0, 20.0)
        rc("mouse", "k=scroll", f"x={round(cx)}", f"y={round(cy)}", "dy=-900", "dx=0", "wait=1")
        rc("grab", "out=" + str(out / "before_shell.png"))

        # Press Shell (wait=0 so we grab frames immediately while worker builds preview and exact!)
        press("Shell", wait_flag=0)
        states = []
        for i in range(18):
            f = out / "build_frames" / f"f{i:02d}.png"
            rc("grab", f"out={f}")
            ns = nodes()
            txt = " | ".join(
                (n.get("text") or n.get("name") or "")
                for n in ns
                if (n.get("bounds") or [0,0,0,0])[2] > 0 and (n.get("bounds") or [0,0,0,0])[0] >= 1070
                and any(k in ((n.get("text") or "") + (n.get("name") or "")) for k in ("mm3", "checking", "Building", "approximate", "about "))
            )
            states.append((i, f.stat().st_size, txt))
            if "volume " in txt and "checking" not in txt and "about " not in txt and "approximate" not in txt and i >= 6:
                break

        for i, sz, txt in states:
            print(f"  frame f{i:02d} ({sz} B): {txt}", flush=True)

        # Ensure settled & read Properties
        wait(lambda: any(n.get("role") == "button" and n.get("name") == "Shell 1" for n in nodes()), "Shell 1")
        press("Shell 1")
        def settled():
            ns = nodes()
            txt = " ".join((n.get("text") or "") + " " + (n.get("name") or "") for n in ns)
            if "checking exact geometry" in txt or "Building" in txt:
                return False
            return bool(re.search(r"\bvolume [\d.,]+ mm3", txt)) and "approximate:" not in txt and "about " not in txt
        wait(settled, "Shell 1 settled")

        for n in nodes():
            b = n.get("bounds") or [0, 0, 0, 0]
            if b[2] > 0 and b[0] >= 1070 and n.get("role") == "static_text":
                t = n.get("text") or n.get("name") or ""
                if any(k in t for k in ("mm3", "Mass", "area", "centre")):
                    print("  Properties:", t, flush=True)

        rc("grab", "out=" + str(out / "corner.png"))
        press("Front")
        press("Fit")
        rc("grab", "out=" + str(out / "front.png"))
        press("Save")
        wait(lambda: "Shell" in part.read_text(), "save")
        shutil.copyfile(part, out / "saved.solid.unchecked")
    finally:
        if p.poll() is None:
            rc("quit")
            p.wait(timeout=HANG)
        log.close()
        print(f"{label} quit exit: {p.returncode}", flush=True)

if __name__ == "__main__":
    run_tree("trial", TRIAL_ROOT)
    run_tree("main", MAIN_ROOT)
