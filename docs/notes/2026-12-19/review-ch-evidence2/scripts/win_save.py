"""Open a COPY in a hidden main window, wait for the false failure at rest, press Save, wait for
the receipt, quit. Usage: python3 -I win_save.py <copy root> <doc copy path> <folder>"""
import json, os, subprocess, sys, time
from pathlib import Path
root, doc, t = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
remote = root / "target/release/solid-remote"
hang = int((root / "tools/gate/hang-seconds").read_text().strip())
(t / "data").mkdir(parents=True, exist_ok=True); (t / "locks").mkdir(exist_ok=True)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=str(t / "data"), SOLID_LOCK_DIR=str(t / "locks"))
log = open(t / "app.log", "w")
p = subprocess.Popen([str(root / "target/release/solid"), "--remote", str(doc)], env=env, stdout=log, stderr=log)
def rc(*a): return subprocess.run([str(remote), str(p.pid), *a], text=True, capture_output=True, timeout=hang)
def until(pred, what):
    end = time.monotonic() + hang
    while time.monotonic() < end:
        r = rc("ui")
        if r.returncode == 0 and pred(r.stdout): return r.stdout
        time.sleep(0.1)
    raise SystemExit(f"waited for {what}")
try:
    until(lambda s: "Sketch 1 (failed)" in s and "Fillet 1 (failed)" in s, "the false failure")
    rc("ui", "act", 'q=role=button name="Save"', "press", "wait=1")
    out = until(lambda s: "Saved" in s, "the save receipt")
    print([l for l in out.splitlines() if "Saved" in l])
finally:
    print(rc("quit").stdout.strip()); p.wait(timeout=hang); log.close()
print("exit", p.returncode)
