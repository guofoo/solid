"""Open a copy hidden; click the Sketch 1 row; observe for OBS seconds (a bounded observation,
recording every change of row, bar and Properties); then press Edit Sketch and observe for
EDIT seconds; print the transitions and the final state of each phase; quit.
Usage: python3 -I win_final.py <copy root> <doc> <folder> <label> <n> <obs> <edit>"""
import json, os, shutil, subprocess, sys, time
from pathlib import Path
root, doc, outdir, label, n, obs, edt = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], int(sys.argv[5]), float(sys.argv[6]), float(sys.argv[7])
remote = root / "target/release/solid-remote"
finals = []
for k in range(1, n + 1):
    t = outdir / f"{label}_{k}"
    if t.exists(): shutil.rmtree(t)
    (t / "data").mkdir(parents=True); (t / "locks").mkdir()
    copy = t / doc.name; shutil.copy2(doc, copy)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=str(t / "data"), SOLID_LOCK_DIR=str(t / "locks"))
    log = open(t / "app.log", "w")
    p = subprocess.Popen([str(root / "target/release/solid"), "--remote", str(copy)], env=env, stdout=log, stderr=log)
    def rc(*a): return subprocess.run([str(remote), str(p.pid), *a], text=True, capture_output=True, timeout=60)
    def look():
        r = rc("ui", "json=1")
        try: ns = json.loads(r.stdout)["trees"][0]["nodes"]
        except Exception: return None
        rows = [x["name"] for x in ns if x["role"] == "button" and ".object_list.list" in x["path"] and x["path"].endswith(".name")]
        sk = next((x for x in rows if x.startswith("Sketch 1")), None)
        ext = next((x for x in rows if x.startswith("Extrude 1")), None)
        status = next((x["name"] for x in ns if x["path"].endswith("status_line.status")), "")
        props = [x["name"] for x in ns if x["path"].startswith("body.1.property_scroll") and x["role"] == "static_text"]
        fin = any(x["role"] == "button" and x["name"] == "Finish Sketch" for x in ns)
        return (sk, ext, status, " | ".join(q for q in props if "Sketch 1" in q or "updating" in q or "Press" in q or "Checking" in q), fin)
    def phase(name, secs):
        start = time.monotonic(); last = None
        while time.monotonic() - start < secs:
            cur = look()
            if cur is None: time.sleep(0.2); continue
            if cur != last:
                print(f"{label}_{k}\t{name}\t{time.monotonic()-start:6.2f}s\trow={cur[0]!r}\text={cur[1]!r}\tbar={cur[2][:260]!r}\tprops={cur[3][:260]!r}\teditor={cur[4]}", flush=True)
                last = cur
            time.sleep(0.2)
        return last
    try:
        start = time.monotonic(); sk = None
        while sk is None and time.monotonic() - start < 120:
            cur = look(); sk = cur and cur[0]
            if sk is None: time.sleep(0.2)
        rc("ui", "act", f'q=role=button name="{sk}"', "press", "wait=1")
        a = phase("REST", obs)
        rc("ui", "act", 'q=role=button name="Edit Sketch"', "press", "wait=1")
        b = phase("EDIT", edt)
    finally:
        print(rc("quit").stdout.strip(), flush=True); p.wait(timeout=120); log.close()
    finals.append((a, b, p.returncode))
    print(f"{label}_{k}\tFINAL REST row={a[0]!r} ext={a[1]!r} bar={a[2]!r} props={a[3]!r}\n{label}_{k}\tFINAL EDIT row={b[0]!r} bar={b[2]!r} props={b[3]!r} editor={b[4]}\texit={p.returncode}", flush=True)
