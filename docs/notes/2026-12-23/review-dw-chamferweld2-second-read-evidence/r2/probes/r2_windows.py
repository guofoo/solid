"""Review DW Round 2 hidden-window inspector for Items 3, 6, and 9.
Opens saved .solid.unchecked documents in hidden windows on trial and base,
selects the target item, waits for exact/settled Properties, captures the full
UI tree, status bar, and Properties lines word-for-word, and stops each window
cleanly with `solid-remote <pid> quit`.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

HANG_SECONDS = 120
root = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
doc_src = Path(sys.argv[3]).resolve()
select_name = sys.argv[4]
case_label = sys.argv[5]

out.mkdir(parents=True, exist_ok=True)
data_dir = out / f"data-{case_label}"
lock_dir = out / f"locks-{case_label}"
data_dir.mkdir(exist_ok=True)
lock_dir.mkdir(exist_ok=True)

doc_copy = out / f"{case_label}.solid.unchecked"
shutil.copy2(doc_src, doc_copy)

app = root / "target/release/solid"
remote = root / "target/release/solid-remote"

env = dict(
    os.environ,
    MAKEPAD_HIDE_WINDOWS="1",
    MAKEPAD_WINDOW="1320x900@1",
    SOLID_DATA_DIR=str(data_dir),
    SOLID_LOCK_DIR=str(lock_dir),
)


def wait_until(fn, pred, desc, max_turns=2000):
    deadline = time.monotonic() + HANG_SECONDS
    for _ in range(max_turns):
        val = fn()
        if pred(val):
            return val
        if time.monotonic() >= deadline:
            raise AssertionError(f"timeout waiting for {desc}: {val}")
        time.sleep(0.06)
    raise AssertionError(f"max turns waiting for {desc}")


class Win:
    def __init__(self, proc):
        self.proc = proc

    def remote(self, *args):
        return subprocess.run(
            [str(remote), str(self.proc.pid), *args],
            text=True,
            capture_output=True,
            timeout=HANG_SECONDS,
        )

    def rc(self, *args):
        r = self.remote(*args)
        assert r.returncode == 0, (args, r.returncode, r.stdout, r.stderr)
        assert "Refused" not in r.stdout, (args, r.stdout)
        return r.stdout

    def ui(self):
        return self.rc("ui")

    def ui_json(self):
        return json.loads(self.rc("ui", "json=1"))

    def expect(self, text):
        return wait_until(self.ui, lambda t: text in t, text)

    def press(self, name, role="button", action="press"):
        self.expect(f'{role} "{name}"')
        out_s = self.rc("ui", "act", f'q=role={role} name="{name}"', action, "wait=1")
        assert "handled:" in out_s, (name, out_s)

    def select(self, name):
        self.press(name)
        self.expect(f'text_field ="{name}"')

    def all_texts_and_buttons(self):
        data = self.ui_json()
        texts = []
        buttons = []
        stack = [data]
        for _ in range(10000):
            if not stack:
                break
            x = stack.pop()
            if isinstance(x, dict):
                r = str(x.get("role", "")).lower()
                if r in ("static_text", "statictext", "label"):
                    for k in ("name", "value", "text", "label"):
                        v = x.get(k)
                        if isinstance(v, str) and v:
                            texts.append(v)
                elif r == "button":
                    nm = x.get("name") or x.get("label") or ""
                    if nm:
                        buttons.append(nm)
                for v in reversed(list(x.values())):
                    if isinstance(v, (dict, list)):
                        stack.append(v)
            elif isinstance(x, list):
                for v in reversed(x):
                    if isinstance(v, (dict, list)):
                        stack.append(v)
        return texts, buttons

    def wait_settled(self):
        def ok(pair):
            texts, _ = pair
            joined = "\n".join(texts)
            if "checking exact geometry" in joined or "building" in joined.lower():
                return False
            if "volume " not in joined and "area " not in joined:
                return False
            return True

        return wait_until(self.all_texts_and_buttons, ok, "settled properties")


log_path = out / f"{case_label}.app.log"
with log_path.open("w") as sink:
    proc = subprocess.Popen(
        [str(app), "--remote", str(doc_copy)],
        env=env,
        stdout=sink,
        stderr=sink,
    )
    w = Win(proc)
    try:
        def ready():
            if proc.poll() is not None:
                raise AssertionError(f"app exited early with {proc.returncode}")
            return w.remote("ui")

        wait_until(ready, lambda r: r.returncode == 0 and 'button "Select"' in r.stdout, "window ready")
        w.select(select_name)
        texts, buttons = w.wait_settled()
        # Capture compact ui tree too for tree hierarchy
        compact_ui = w.ui()
        (out / f"{case_label}.ui.txt").write_text(compact_ui)
        (out / f"{case_label}.ui.json").write_text(json.dumps(w.ui_json(), indent=2))
        # Deduplicate preserving order
        seen = set()
        uniq_texts = []
        for t in texts:
            if t not in seen:
                seen.add(t)
                uniq_texts.append(t)
        res = {
            "case": case_label,
            "pid": proc.pid,
            "select": select_name,
            "static_texts": uniq_texts,
            "tree_buttons": [
                b for b in buttons
                if any(b.startswith(p) for p in ("Part ", "Union", "Chamfer", "Extrude", "Sketch", "Linear", "Mirror", "Hole", "Cut"))
            ],
            "compact_ui_lines": [line for line in compact_ui.splitlines() if any(k in line for k in ("Part ", "Union", "Chamfer", "Extrude", "Sketch", "Linear", "volume ", "area ", "centre ", "Mass", "status", "Ready", "Selected"))],
        }
        (out / f"{case_label}.json").write_text(json.dumps(res, indent=2))
        print(json.dumps(res, indent=2))
    finally:
        if proc.poll() is None:
            r = w.remote("quit")
            print(f"{case_label} quit_rc={r.returncode} stdout={r.stdout.strip()} pid={proc.pid}", file=sys.stderr)
            proc.wait(timeout=HANG_SECONDS)
        print(f"{case_label} process_exit={proc.returncode} pid={proc.pid}", file=sys.stderr)
        assert proc.returncode == 0, f"non-zero exit: {proc.returncode}"
