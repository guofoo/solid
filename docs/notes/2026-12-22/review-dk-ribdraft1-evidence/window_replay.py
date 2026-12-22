import contextlib
import json
import math
import os
import re
import subprocess
import sys
import time
from pathlib import Path

HANG = 120
REPORT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dk")
WIN_DIR = REPORT_DIR / "win"
WIN_DIR.mkdir(parents=True, exist_ok=True)


def wait(read, accept, desc):
    deadline = time.monotonic() + HANG
    last = None
    while time.monotonic() < deadline:
        last = read()
        if accept(last):
            return last
        time.sleep(0.08)
    raise AssertionError(f"timeout waiting for {desc}: {str(last)[-2000:]}")


class Window:
    def __init__(self, remote_bin, proc):
        self.remote_bin = remote_bin
        self.proc = proc

    def remote(self, *args):
        return subprocess.run(
            [str(self.remote_bin), str(self.proc.pid), *args],
            text=True,
            capture_output=True,
            timeout=HANG,
        )

    def rc(self, *args):
        r = self.remote(*args)
        if r.returncode != 0:
            raise RuntimeError(f"solid-remote {args} failed ({r.returncode}): {r.stderr} {r.stdout}")
        return r.stdout

    def ui(self):
        return self.rc("ui")

    def ui_json(self):
        return json.loads(self.rc("ui", "json=1"))

    def expect(self, text):
        return wait(self.ui, lambda t: text in t, text)

    def press(self, name):
        self.expect(f'button "{name}"')
        ans = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in ans, (name, ans)

    def _extract_nodes(self, data):
        if isinstance(data, list):
            return data
        if isinstance(data, dict):
            if "trees" in data:
                out = []
                for t in data["trees"]:
                    out.extend(t.get("nodes", []))
                return out
            for k in ("matches", "nodes", "results", "items"):
                if k in data and isinstance(data[k], list):
                    return data[k]
            if "node" in data and isinstance(data["node"], dict):
                return [data["node"]]
            return [data]
        return []

    def find_field_json(self, index):
        raw = self.rc("ui", "find", "role=text_field", f"nth={index}", "json=1")
        nodes = self._extract_nodes(json.loads(raw))
        assert nodes, raw
        return nodes[0]

    def all_fields_json(self):
        raw = self.rc("ui", "find", "role=text_field", "json=1")
        return self._extract_nodes(json.loads(raw))

    def static_texts_json(self):
        raw = self.rc("ui", "find", "role=static_text", "json=1")
        nodes = self._extract_nodes(json.loads(raw))
        out = []
        for n in nodes:
            txt = n.get("name") or n.get("value") or n.get("label") or ""
            if txt:
                out.append(txt)
        return out

    def set_field(self, index, value, enter=True):
        wait(lambda: len(self.all_fields_json()), lambda c: c > index, f"text_field[{index}]")
        node = self.find_field_json(index)
        nid = node.get("id") or node.get("node") or node.get("handle")
        assert nid is not None, f"unknown node keys: {node}"
        cur = node.get("value") or ""
        ans = self.rc("ui", "type", f"node={nid}", f"t={value}", "from=0", f"to={len(cur)}")
        assert "handled:" in ans, (index, value, ans)
        after = self.find_field_json(index).get("value") or ""
        assert after == str(value), f"field {index} readback {after!r} != {value!r}"
        if enter:
            self.rc("key", "c=ReturnKey", "wait=1")

    def canvas(self):
        node = self.rc("ui", "find", "role=canvas")
        return tuple(map(int, re.search(r"(\d+),(\d+) (\d+)x(\d+)", node).groups()))

    def click(self, x, y, shift=False):
        self.rc("mouse", "k=move", f"x={x}", f"y={y}", "wait=1")
        self.rc("mouse", "k=click", f"x={x}", f"y={y}", f"shift={int(shift)}", "wait=1")

    def sketch_point(self, u, v, shift=False):
        x, y, w, h = self.canvas()
        mm = min(w, h) / 200.0
        px = round(x + w / 2 + u * mm)
        py = round(y + h / 2 - v * mm)
        self.click(px, py, shift=shift)

    def settled_properties(self, label):
        def ready(_):
            texts = self.static_texts_json()
            joined = "\n".join(texts)
            if "checking exact geometry" in joined:
                return False
            return ("mm3" in joined) and ("mm2" in joined)
        wait(lambda: None, ready, f"{label} settled properties")
        return self.static_texts_json()


@contextlib.contextmanager
def opened(worktree: Path, doc_path: Path, label: str):
    app = worktree / "target/release/solid"
    remote = worktree / "target/release/solid-remote"
    data_dir = WIN_DIR / f"data_{label}"
    lock_dir = WIN_DIR / f"locks_{label}"
    data_dir.mkdir(parents=True, exist_ok=True)
    lock_dir.mkdir(parents=True, exist_ok=True)
    env = dict(
        os.environ,
        MAKEPAD_HIDE_WINDOWS="1",
        MAKEPAD_WINDOW="1320x820@1",
        SOLID_DATA_DIR=str(data_dir),
        SOLID_LOCK_DIR=str(lock_dir),
    )
    log_path = WIN_DIR / f"{label}.log"
    with log_path.open("w") as sink:
        proc = subprocess.Popen([str(app), "--remote", str(doc_path)], env=env, stdout=sink, stderr=sink)
        w = Window(remote, proc)
        print(f"WINDOW_OPEN label={label} pid={proc.pid} worktree={worktree.name} file={doc_path.name}", flush=True)
        def ready():
            if proc.poll() is not None:
                raise RuntimeError(f"{label} exited early with {proc.returncode}; log:\n{log_path.read_text()}")
            return w.remote("ui")
        try:
            wait(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, f"{label} launch")
            yield w
        finally:
            if proc.poll() is None:
                out = w.rc("quit")
                rc = proc.wait(timeout=HANG)
                print(f"WINDOW_CLOSE label={label} pid={proc.pid} method=solid-remote-quit exit={rc}", flush=True)
            else:
                print(f"WINDOW_CLOSE label={label} pid={proc.pid} method=already-exited exit={proc.returncode}", flush=True)


def replay_fault(worktree: Path, tag: str):
    doc_path = WIN_DIR / f"fault_{tag}.solid"
    doc_path.write_text(json.dumps({
        "format": "solid-document",
        "version": 1,
        "units": "mm",
        "next_id": 1,
        "items": [],
    }))
    draft_deg = f"{math.degrees(math.atan(0.03)):.15f}"
    with opened(worktree, doc_path, f"fault_{tag}") as w:
        # 1. Sketch Front (XY): Centre Rectangle 80 x 60 at (0, 0)
        w.press("Sketch Front")
        w.expect("Line: click the corners")
        w.press("Centre Rectangle")
        w.sketch_point(0, 0)
        w.set_field(0, "80 x 60")
        w.expect("Added Centre Rectangle")
        w.press("Finish Sketch")

        # 2. Extrude: Depth 40, Draft atan(0.03)
        w.press("Extrude")
        w.expect('button "Extrude 1"')
        w.press("Extrude 1")
        w.expect('text_field ="Extrude 1"')
        fields = w.all_fields_json()
        print(f"[{tag}] Extrude fields: {[(i, f.get('name'), f.get('value')) for i, f in enumerate(fields)]}", flush=True)
        # Typically: 0=Name, 1=Depth, 2=Draft
        w.set_field(1, "40")
        w.set_field(2, draft_deg)
        props_ex = w.settled_properties(f"{tag} Extrude")
        print(f"[{tag}] After Extrude+Draft:", [t for t in props_ex if "mm" in t or "about" in t or "Draft" in t], flush=True)

        # 3. Sketch Top (XZ): open polyline (-10,-40) -> (-10,-52) -> (10,-52) -> (10,-40)
        w.press("Sketch Top")
        w.expect("Line: click the corners")
        # Click 4 skewed points so no H/V auto-relations move other points when editing U/V!
        raw_pts = [(-14, -36), (-8, -54), (13, -50), (7, -39)]
        targets = [(-10, -40), (-10, -52), (10, -52), (10, -40)]
        for u, v in raw_pts:
            w.sketch_point(u, v)
        w.rc("key", "c=Escape", "wait=1")
        w.press("Pick")
        for idx, ((cu, cv), (tu, tv)) in enumerate(zip(raw_pts, targets)):
            w.sketch_point(cu, cv)
            w.expect("at (")
            flds = w.all_fields_json()
            uv = [i for i, f in enumerate(flds) if "sketch_size" not in (f.get("path") or "")]
            assert len(uv) >= 2, flds
            u_i, v_i = uv[-2], uv[-1]
            w.set_field(u_i, str(tu))
            w.set_field(v_i, str(tv))
        w.press("Finish Sketch")

        # 4. Rib: Thickness 12
        w.press("Rib")
        w.expect('button "Rib 1"')
        w.press("Rib 1")
        w.expect('text_field ="Rib 1"')
        fields = w.all_fields_json()
        print(f"[{tag}] Rib fields: {[(i, f.get('name'), f.get('value')) for i, f in enumerate(fields)]}", flush=True)
        w.set_field(1, "12")
        props_rib = w.settled_properties(f"{tag} Rib")
        print(f"[{tag}] After Rib:", [t for t in props_rib if "mm" in t or "about" in t], flush=True)

        # 5. Select bottom face (Back view, center of canvas) and Shell 0.5 mm
        w.press("Select")
        w.press("Back")
        w.press("Fit")
        cx, cy, cw, ch = w.canvas()
        w.click(cx + cw // 2, cy + ch // 2)
        w.expect("Selected: 1 face")
        w.press("Shell")
        w.expect('button "Shell 1"')
        w.press("Shell 1")
        w.expect('text_field ="Shell 1"')
        fields = w.all_fields_json()
        print(f"[{tag}] Shell fields: {[(i, f.get('name'), f.get('value')) for i, f in enumerate(fields)]}", flush=True)
        w.set_field(1, "0.5")
        props_sh = w.settled_properties(f"{tag} Shell")
        print(f"[{tag}] After Shell 0.5:", [t for t in props_sh if "mm" in t or "about" in t or "approx" in t.lower() or "draft" in t.lower()], flush=True)
        w.press("Save")
        w.expect("Saved ")

    saved = json.loads(doc_path.read_text())
    for it in saved["items"]:
        if "extrude" in it:
            print(f"[{tag}] Saved extrude: {it['extrude']}", flush=True)
        if "rib" in it:
            print(f"[{tag}] Saved rib: {it['rib']}", flush=True)
        if "shell" in it:
            print(f"[{tag}] Saved shell: {it['shell']}", flush=True)
        if "sketch" in it and it["id"] != 1:
            print(f"[{tag}] Saved rib sketch points: {it['sketch'].get('points')}", flush=True)


if __name__ == "__main__":
    branch_wt = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm")
    main_wt = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewSm")
    which = sys.argv[1] if len(sys.argv) > 1 else "both"
    if which in ("branch", "both"):
        replay_fault(branch_wt, "branch")
    if which in ("main", "both"):
        replay_fault(main_wt, "main")
