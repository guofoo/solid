"""Beside a failed row (Fillet 1 failed; a free walk-up sketch): (1) click the failed row and the
sketch row, reading the bar; (2) Top, Fit, click the middle of the view, Sketch on Face,
Rectangle by two clicks, Finish Sketch; read the bar and the rows at each step. Then quit.
Usage: python3 -I win_face.py <copy root> <doc> <folder> <label>"""
import json, os, re, shutil, subprocess, sys, time
from pathlib import Path
root, doc, outdir, label = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4]
remote = root / "target/release/solid-remote"
hang = int((root / "tools/gate/hang-seconds").read_text().strip())
t = outdir / label
if t.exists(): shutil.rmtree(t)
(t / "data").mkdir(parents=True); (t / "locks").mkdir()
copy = t / doc.name; shutil.copy2(doc, copy)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1", SOLID_DATA_DIR=str(t / "data"), SOLID_LOCK_DIR=str(t / "locks"))
log = open(t / "app.log", "w")
p = subprocess.Popen([str(root / "target/release/solid"), "--remote", str(copy)], env=env, stdout=log, stderr=log)
def rc(*a): return subprocess.run([str(remote), str(p.pid), *a], text=True, capture_output=True, timeout=hang)
def view():
    r = rc("ui", "json=1")
    try: ns = json.loads(r.stdout)["trees"][0]["nodes"]
    except Exception: return None
    rows = [x["name"] for x in ns if x["role"] == "button" and ".object_list.list" in x["path"] and x["path"].endswith(".name")]
    status = next((x["name"] for x in ns if x["path"].endswith("status_line.status")), "")
    return rows, status
def until(pred, what):
    end = time.monotonic() + hang
    while time.monotonic() < end:
        v = view()
        if v and pred(v): return v
        time.sleep(0.2)
    raise SystemExit(f"{label}: waited {hang}s for {what}")
def press(name):
    return rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1").stdout.strip()[:80]
def click(x, y):
    for k in ("move", "click"): rc("mouse", f"k={k}", f"x={round(x)}", f"y={round(y)}", "wait=1")
def show(step):
    v = view(); print(f"{label}\t{step}\trows={v[0]!r}\tbar={v[1]!r}", flush=True)
try:
    # The history has answered when the free sketch row has its final form and Fillet 1 failed.
    until(lambda v: any(r.startswith("Fillet 1 (failed)") for r in v[0]), "Fillet 1 (failed)")
    end = time.monotonic() + 30
    while time.monotonic() < end: time.sleep(0.5)  # bounded observation: let the history land
    show("at rest")
    press("Fillet 1 (failed)"); time.sleep(1); show("Fillet 1 row clicked")
    sk = next(r for r in view()[0] if r.startswith("Sketch 1")); press(sk); time.sleep(1); show("Sketch 1 row clicked")
    press("Top"); press("Fit"); time.sleep(1)
    m = re.search(r" (\d+),(\d+) (\d+)x(\d+)", rc("ui", "find", "role=canvas").stdout)
    x, y, w, h = map(int, m.groups())
    click(x + w / 2 - 20, y + h / 2 + 10); time.sleep(1); show("face clicked")
    print(label, "Sketch on Face:", press("Sketch on Face"), flush=True); time.sleep(2); show("Sketch on Face pressed")
    print(label, "Rectangle:", press("Rectangle"), flush=True)
    click(x + w / 2 - 60, y + h / 2 - 30); click(x + w / 2 - 20, y + h / 2 + 10); time.sleep(1); show("rectangle drawn")
    print(label, "Finish:", press("Finish Sketch"), flush=True); time.sleep(3); show("Finish Sketch pressed")
    end = time.monotonic() + 20
    while time.monotonic() < end: time.sleep(0.5)
    show("after the finish, 20 s on")
finally:
    print(rc("quit").stdout.strip()); p.wait(timeout=hang); log.close()
print(f"{label}\texit={p.returncode}")
