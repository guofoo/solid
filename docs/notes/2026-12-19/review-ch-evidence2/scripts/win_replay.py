"""Review CH: open a COPY of a document in a hidden window, read the sketch's row, the bar
and Properties at rest without pressing Edit Sketch, then after a click on the row, then after
Edit Sketch; quit through the remote client. N openings. Usage:
  python3 -I win_replay.py <copy root> <doc> <out dir> <label> <n>
Every wait is for something observed, bounded by tools/gate/hang-seconds."""
import json, os, shutil, subprocess, sys, time
from pathlib import Path

root, doc, outdir, label, n = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], int(sys.argv[5])
app = root / "target/release/solid"
remote = root / "target/release/solid-remote"
hang = int((root / "tools/gate/hang-seconds").read_text().strip())
outdir.mkdir(parents=True, exist_ok=True)

def rc(pid, *args):
    r = subprocess.run([str(remote), str(pid), *args], text=True, capture_output=True, timeout=hang)
    return r

def nodes(pid):
    r = rc(pid, "ui", "json=1")
    if r.returncode != 0:
        return None
    try:
        return json.loads(r.stdout)["trees"][0]["nodes"]
    except Exception:
        return None

def view(ns):
    rows = [x["name"] for x in ns if x["role"] == "button" and ".object_list.list" in x["path"] and x["path"].endswith(".name")]
    status = [x["name"] for x in ns if x["path"].endswith("status_line.status")]
    props = [x["name"] for x in ns if x["path"].startswith("body.1.property_scroll") and x["role"] == "static_text" and x["path"] != "body.1.property_scroll"]
    buttons = [x["name"] for x in ns if x["role"] == "button"]
    return {"rows": rows, "status": status[0] if status else "", "props": props, "finish": "Finish Sketch" in buttons}

def until(pid, pred, what):
    end = time.monotonic() + hang
    last = None
    while time.monotonic() < end:
        ns = nodes(pid)
        if ns is not None:
            last = view(ns)
            if pred(last):
                return last
        time.sleep(0.1)
    raise SystemExit(f"{label}: waited {hang}s for {what}; last {last}")

def settled(pid):
    r = rc(pid, "settled")
    try:
        d = json.loads(r.stdout.strip().splitlines()[-1])
        return d.get("settled") and not d.get("pool", {}).get("running") and not any(d.get("pool", {}).get("queued", [0]))
    except Exception:
        return False

def at_rest(pid, pred, what):
    """The view satisfies pred and is the same on three reads in a row, each with the app's
    pool idle and nothing to draw."""
    end = time.monotonic() + hang
    same, prev = 0, None
    while time.monotonic() < end:
        v = until(pid, pred, what)
        if settled(pid) and v == prev:
            same += 1
            if same >= 3:
                return v
        else:
            same = 0
        prev = v
        time.sleep(0.1)
    raise SystemExit(f"{label}: never at rest for {what}")

def sketch_row(v):
    return next((r for r in v["rows"] if r.startswith("Sketch 1")), None)

results = []
for k in range(1, n + 1):
    t = outdir / f"{label}_{k}"
    if t.exists():
        shutil.rmtree(t)
    (t / "data").mkdir(parents=True)
    (t / "locks").mkdir()
    copy = t / doc.name
    shutil.copy2(doc, copy)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=str(t / "data"), SOLID_LOCK_DIR=str(t / "locks"))
    log = open(t / "app.log", "w")
    proc = subprocess.Popen([str(app), "--remote", str(copy)], env=env, stdout=log, stderr=log)
    pid = proc.pid
    try:
        def ready(v):
            return any(r.startswith("Fillet 1") for r in v["rows"]) and sketch_row(v) is not None \
                and all(w not in (" ".join(v["rows"]) + v["status"] + " ".join(v["props"])).lower() for w in ("checking", "building", "updating")) \
                and os.environ.get("REQUIRE", "") in (" ".join(v["rows"]) + " " + v["status"])
        rest = at_rest(pid, ready, "rows at rest")
        act = rc(pid, "ui", "act", f'q=role=button name="{sketch_row(rest)}"', "press", "wait=1")
        clicked = at_rest(pid, ready, "rows after the click")
        act2 = rc(pid, "ui", "act", 'q=role=button name="Edit Sketch"', "press", "wait=1")
        def opened(v):
            s = v["status"].lower()
            return v["finish"] or ("checking" not in s and "waits" in s) or "is gone" in s or "failed" in s
        edit = at_rest(pid, lambda v: opened(v) and "checking" not in v["status"].lower(), "after Edit Sketch")
        rec = {"k": k, "rest": rest, "clicked": clicked, "edit": edit, "act": act.returncode, "act2": act2.returncode}
    finally:
        q = rc(pid, "quit")
        try:
            proc.wait(timeout=hang)
        except subprocess.TimeoutExpired:
            print(f"{label}_{k}: still running after quit; left for the caller to see", flush=True)
        log.close()
    rec["exit"] = proc.returncode
    results.append(rec)
    def fmt(v):
        return f"row={sketch_row(v)!r} ext={[r for r in v['rows'] if r.startswith('Extrude')]} bar={v['status']!r} props={v['props']!r} editor={v['finish']}"
    print(f"{label}\t{k}\tREST {fmt(rec['rest'])}\n{label}\t{k}\tCLICK {fmt(rec['clicked'])}\n{label}\t{k}\tEDIT {fmt(rec['edit'])}\texit={rec['exit']}", flush=True)

def gone(v):
    return "is gone" in v["status"] or any("is gone" in p for p in v["props"]) or "(failed)" in (sketch_row(v) or "")
summary = {s: sum(1 for r in results if gone(r[s])) for s in ("rest", "clicked", "edit")}
print(f"SUMMARY\t{label}\tn={n}\tgone_or_failed rest={summary['rest']} click={summary['clicked']} edit={summary['edit']}\texits={[r['exit'] for r in results]}", flush=True)
(outdir / f"{label}.json").write_text(json.dumps(results, indent=1))
