"""Open a copy hidden and record every change of the Sketch 1 row, the bar and `settled`, for
at most SECONDS (an observation window, bounded), then quit.
Usage: python3 -I win_timeline.py <copy root> <doc> <folder> <label> <seconds>"""
import json, os, shutil, subprocess, sys, time
from pathlib import Path
root, doc, outdir, label, secs = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], float(sys.argv[5])
remote = root / "target/release/solid-remote"
t = outdir / label
if t.exists(): shutil.rmtree(t)
(t / "data").mkdir(parents=True); (t / "locks").mkdir()
copy = t / doc.name; shutil.copy2(doc, copy)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=str(t / "data"), SOLID_LOCK_DIR=str(t / "locks"))
log = open(t / "app.log", "w")
p = subprocess.Popen([str(root / "target/release/solid"), "--remote", str(copy)], env=env, stdout=log, stderr=log)
def rc(*a): return subprocess.run([str(remote), str(p.pid), *a], text=True, capture_output=True, timeout=60)
start = time.monotonic(); last = None; clicked = False
try:
    while time.monotonic() - start < secs:
        r = rc("ui", "json=1")
        try: ns = json.loads(r.stdout)["trees"][0]["nodes"]
        except Exception: time.sleep(0.2); continue
        rows = [x["name"] for x in ns if x["role"] == "button" and ".object_list.list" in x["path"] and x["path"].endswith(".name")]
        sk = next((x for x in rows if x.startswith("Sketch 1")), None)
        if sk and not clicked:
            rc("ui", "act", f'q=role=button name="{sk}"', "press", "wait=1"); clicked = True; continue
        status = next((x["name"] for x in ns if x["path"].endswith("status_line.status")), "")
        props = [x["name"] for x in ns if x["path"].startswith("body.1.property_scroll") and x["role"] == "static_text"]
        st = rc("settled").stdout.strip().splitlines()[-1:] 
        cur = (sk, status[:200], " | ".join(p for p in props if "Sketch 1" in p or "updating" in p)[:200])
        if cur != last:
            print(f"{label}\t{time.monotonic()-start:7.2f}s\trow={cur[0]!r}\tbar={cur[1]!r}\tprops={cur[2]!r}\tsettled={st}", flush=True)
            last = cur
        time.sleep(0.2)
finally:
    print(rc("quit").stdout.strip()); p.wait(timeout=120); log.close()
print(f"{label}\texit={p.returncode}")
