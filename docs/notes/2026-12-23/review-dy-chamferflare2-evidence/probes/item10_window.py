import contextlib, json, os, shutil, subprocess, sys, time
from pathlib import Path

root = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
label = sys.argv[3]
src_doc = Path(sys.argv[4]).resolve()
reopen_only = len(sys.argv) > 5 and sys.argv[5] == "--reopen-only"
hang = int((root / "tools/gate/hang-seconds").read_text().strip())

app = root / "target/release/solid"
remote = root / "target/release/solid-remote"
out.mkdir(parents=True, exist_ok=True)
data_dir = out / f"data-{label}"
lock_dir = out / f"locks-{label}"
data_dir.mkdir(parents=True, exist_ok=True)
lock_dir.mkdir(parents=True, exist_ok=True)

doc_path = out / f"named-plate-{label}.solid.unchecked"
if not reopen_only:
    shutil.copyfile(src_doc, doc_path)

def wait(proc, read, cond, what):
    deadline = time.monotonic() + hang
    last = None
    for _ in range(20000):
        if proc.poll() is not None:
            raise AssertionError(f"window exited early with rc={proc.returncode} while waiting for {what}")
        if time.monotonic() >= deadline:
            break
        last = read()
        if cond(last):
            return last
        time.sleep(0.08)
    raise AssertionError(f"timed out waiting for {what}; last={str(last)[-2000:]}")

class Win:
    def __init__(self, proc):
        self.proc = proc
    def rc(self, *args):
        return subprocess.run(
            [str(remote), str(self.proc.pid), *args],
            capture_output=True, text=True, timeout=hang
        ).stdout
    def ui_compact(self):
        return self.rc("ui")
    def see(self, text):
        return wait(self.proc, self.ui_compact, lambda t: text in t, f"see {text!r}")
    def press(self, name):
        self.see(f'button "{name}"')
        reply = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in reply, (name, reply)
    def settled_props(self):
        def read():
            raw = self.rc("ui", "json=1")
            try:
                d = json.loads(raw)
            except Exception:
                return None
            nodes = [n for t in d.get("trees", []) for n in t.get("nodes", [])]
            props = {}
            for n in nodes:
                p = n.get("path", "")
                s = n.get("text") or n.get("name") or n.get("value") or ""
                if (p.endswith(".measure") or p.endswith(".body_mass") or p.endswith(".mass_note")
                        or p.endswith(".status") or "approx" in p or "approximate:" in s
                        or "readout" in p and s):
                    props[p] = s
            joined = " ".join(props.values())
            if "checking exact" in joined or "building" in joined.lower():
                return None
            if any(k.endswith(".measure") and props[k] for k in props):
                return props
            return None
        return wait(self.proc, read, lambda p: p is not None, "settled properties")

@contextlib.contextmanager
def opened(path, run_name):
    log_path = out / f"{label}-{run_name}.app.log"
    env = dict(
        os.environ,
        MAKEPAD_HIDE_WINDOWS="1",
        SOLID_DATA_DIR=str(data_dir),
        SOLID_LOCK_DIR=str(lock_dir),
    )
    with log_path.open("w") as log:
        proc = subprocess.Popen([str(app), "--remote", str(path)], env=env, stdout=log, stderr=log)
        w = Win(proc)
        try:
            w.see('button "Select"')
            print(f"[{label}/{run_name}] started pid={proc.pid}", flush=True)
            yield w
        finally:
            if proc.poll() is None:
                q = w.rc("quit")
                proc.wait(timeout=hang)
                print(f"[{label}/{run_name}] quit pid={proc.pid} rc={proc.returncode} reply={q.strip()!r}", flush=True)
            else:
                print(f"[{label}/{run_name}] exited pid={proc.pid} rc={proc.returncode}", flush=True)

report = {}
if not reopen_only:
    with opened(doc_path, "first") as w:
        w.press("Chamfer 1")
        report["initial_chamfer1"] = w.settled_props()
        print(f"[{label}] initial Chamfer 1:", report["initial_chamfer1"], flush=True)

        w.press("Delete")
        wait(w.proc, w.ui_compact, lambda t: 'button "Chamfer 1"' not in t, "Chamfer 1 deleted")
        w.press("Hole 1")
        report["after_delete_hole1"] = w.settled_props()
        print(f"[{label}] after Delete (Hole 1):", report["after_delete_hole1"], flush=True)

        w.press("Undo")
        w.see('button "Chamfer 1"')
        w.press("Chamfer 1")
        report["after_undo_chamfer1"] = w.settled_props()
        print(f"[{label}] after Undo (Chamfer 1):", report["after_undo_chamfer1"], flush=True)

        w.press("Redo")
        wait(w.proc, w.ui_compact, lambda t: 'button "Chamfer 1"' not in t, "Chamfer 1 redone-deleted")
        w.press("Hole 1")
        report["after_redo_hole1"] = w.settled_props()
        print(f"[{label}] after Redo (Hole 1):", report["after_redo_hole1"], flush=True)

        w.press("Undo")
        w.see('button "Chamfer 1"')
        w.press("Chamfer 1")
        report["after_second_undo_chamfer1"] = w.settled_props()
        print(f"[{label}] after second Undo (Chamfer 1):", report["after_second_undo_chamfer1"], flush=True)

        w.press("Save")
        w.see(f"Saved {doc_path}")
        print(f"[{label}] saved {doc_path}", flush=True)

with opened(doc_path, "reopen") as w:
    w.press("Chamfer 1")
    report["reopened_chamfer1"] = w.settled_props()
    print(f"[{label}] reopened Chamfer 1:", report["reopened_chamfer1"], flush=True)

out_json = out / f"item10-{label}{'-reopen' if reopen_only else ''}.json"
out_json.write_text(json.dumps(report, indent=2))
print(f"[{label}] DONE -> {out_json}", flush=True)
