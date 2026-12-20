"""Open hidden; observe 25 s (bounded); click Sketch 1 and read; click Fillet 1 (failed), then
Sketch 1, and read; click Intersect 1 (failed), then Sketch 1, and read. Quit.
Usage: python3 -I win_clickorder.py <copy root> <doc> <folder> <label>"""
import json, os, shutil, subprocess, sys, time
from pathlib import Path
root, doc, outdir, label = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4]
remote = root / "target/release/solid-remote"
t = outdir / label
if t.exists(): shutil.rmtree(t)
(t / "data").mkdir(parents=True); (t / "locks").mkdir()
copy = t / doc.name; shutil.copy2(doc, copy)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=str(t / "data"), SOLID_LOCK_DIR=str(t / "locks"))
log = open(t / "app.log", "w")
p = subprocess.Popen([str(root / "target/release/solid"), "--remote", str(copy)], env=env, stdout=log, stderr=log)
def rc(*a): return subprocess.run([str(remote), str(p.pid), *a], text=True, capture_output=True, timeout=120)
def view():
    try: ns = json.loads(rc("ui", "json=1").stdout)["trees"][0]["nodes"]
    except Exception: return None
    rows = [x["name"] for x in ns if x["role"] == "button" and ".object_list.list" in x["path"] and x["path"].endswith(".name")]
    status = next((x["name"] for x in ns if x["path"].endswith("status_line.status")), "")
    props = [x["name"] for x in ns if x["path"].startswith("body.1.property_scroll") and x["role"] == "static_text" and "Sketch 1 " in x["name"]]
    return rows, status, props
def press_row(prefix):
    v = view(); name = next(r for r in v[0] if r.startswith(prefix))
    rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
def observe(secs):
    end = time.monotonic() + secs
    while time.monotonic() < end: time.sleep(0.25)
def show(step):
    v = view(); sk = next((r for r in v[0] if r.startswith("Sketch 1")), None)
    print(f"{label}\t{step}\trow={sk!r}\tbar={v[1][:300]!r}\tprops={v[2]!r}", flush=True)
try:
    start = time.monotonic()
    while view() is None and time.monotonic() - start < 120: time.sleep(0.25)
    observe(25)
    press_row("Sketch 1"); observe(3); show("Sketch 1")
    press_row("Fillet 1"); observe(3); show("Fillet 1 selected")
    press_row("Sketch 1"); observe(3); show("then Sketch 1")
    press_row("Intersect 1"); observe(3); show("Intersect 1 selected")
    press_row("Sketch 1"); observe(3); show("then Sketch 1")
finally:
    print(rc("quit").stdout.strip()); p.wait(timeout=120); log.close()
print(f"{label}\texit={p.returncode}")
