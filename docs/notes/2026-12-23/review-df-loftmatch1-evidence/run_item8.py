import json, os, re, subprocess, sys, time
from pathlib import Path

DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df")
TRIAL = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
BASE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/trialB")
DOCS = DIR / "item8_docs"
HANG = 180

def wait(fn, pred, what):
    end = time.monotonic() + HANG
    last = None
    while time.monotonic() < end:
        try:
            last = fn()
        except Exception as e:
            last = repr(e)
        else:
            if pred(last):
                return last
        time.sleep(0.1)
    raise RuntimeError(f"timeout waiting for {what}; last={str(last)[-1500:]}")

class AppWin:
    def __init__(self, root: Path, doc_path: Path, tag: str):
        self.app = root / "target/release/solid"
        self.remote = root / "target/release/solid-remote"
        self.data = DIR / f"win_data_{tag}"
        self.locks = DIR / f"win_locks_{tag}"
        self.data.mkdir(parents=True, exist_ok=True)
        self.locks.mkdir(parents=True, exist_ok=True)
        self.log_path = DIR / f"win_{tag}.log"
        self.log = self.log_path.open("w")
        env = dict(os.environ)
        env["MAKEPAD_HIDE_WINDOWS"] = "1"
        env["MAKEPAD_WINDOW"] = "1320x820@1"
        env["SOLID_DATA_DIR"] = str(self.data)
        env["SOLID_LOCK_DIR"] = str(self.locks)
        self.proc = subprocess.Popen(
            [str(self.app), "--remote", str(doc_path)],
            stdout=self.log, stderr=self.log, env=env
        )
        self.pid = self.proc.pid
        self.tag = tag

    def rc(self, *args):
        r = subprocess.run([str(self.remote), str(self.pid), *args], text=True, capture_output=True, timeout=HANG)
        return r.stdout

    def ui(self):
        return self.rc("ui")

    def wait_ready(self):
        wait(self.ui, lambda u: 'button "Select"' in u and '3D view' in u, f"{self.tag} ready")

    def wait_settled_with_measure(self, must_contain=None):
        def settled(u):
            if not u or 'button "Select"' not in u:
                return False
            if "checking exact geometry" in u or "updating..." in u or "building" in u:
                return False
            if "mm3" not in u:
                return False
            if must_contain and must_contain not in u:
                return False
            return True
        return wait(self.ui, settled, f"{self.tag} settled ({must_contain})")

    def press(self, name):
        out = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in out, f"press {name} failed: {out}"

    def select_row(self, name):
        wait(self.ui, lambda u: f'button "{name}"' in u, f"{self.tag} row {name}")
        self.press(name)
        wait(self.ui, lambda u: f'text_field ="{name}"' in u, f"{self.tag} selected {name}")

    def enter_field_checked(self, nth: int, new_text: str):
        node_out = self.rc("ui", "find", "role=text_field", f"nth={nth}")
        m = re.search(r'#([a-f0-9]+) text_field ="([^"]*)"', node_out)
        assert m, f"no text_field nth={nth}: {node_out}"
        node_id, old_val = m.group(1), m.group(2)
        out = self.rc("ui", "type", f"node={node_id}", f"t={new_text}", "from=0", f"to={len(old_val)}")
        assert "handled:" in out, f"type into field {nth} failed: {out}"
        # Read back with json=1 before Return (N-364)
        rb = self.rc("ui", "find", "role=text_field", f"nth={nth}", "json=1")
        assert f'"{new_text}"' in rb, f"read-back mismatch before Return: {rb}"
        self.rc("key", "c=ReturnKey", "wait=1")

    def quit_clean(self):
        if self.proc.poll() is None:
            qout = self.rc("quit")
            self.proc.wait(timeout=HANG)
            self.log.close()
            return f"pid={self.pid} exited={self.proc.returncode} via solid-remote quit ({qout.strip()})"
        self.log.close()
        return f"pid={self.pid} already exited={self.proc.returncode}"

def extract_summary(ui: str):
    # Extract object list (tree), status bar, and Properties panel static_text/text_field
    lines = ui.splitlines()
    tree = []
    in_list = False
    list_depth = 0
    for ln in lines:
        if " list " in ln and not in_list:
            in_list = True
            list_depth = len(ln) - len(ln.lstrip(" "))
            continue
        if in_list:
            d = len(ln) - len(ln.lstrip(" "))
            if d <= list_depth:
                in_list = False
            elif ' button "' in ln:
                m = re.search(r'button "([^"]*)" [a-z,]* ([0-9.]+),', ln)
                if m:
                    tree.append((float(m.group(2)), m.group(1)))
    if tree:
        min_x = min(x for x, _ in tree)
        tree_str = ", ".join((">" * max(0, int((x - min_x) / 16 + 0.25))) + name for x, name in tree)
    else:
        tree_str = ""
    # Properties lines: static_text and text_field at x >= 1050 (right panel)
    props = []
    status = []
    for ln in lines:
        m = re.search(r'(static_text|text_field) =?"([^"]*)"', ln)
        cm = re.search(r' (\d+(?:\.\d+)?),(\d+(?:\.\d+)?) \d+', ln)
        if m and cm:
            role, txt, xs, ys = m.group(1), m.group(2), float(cm.group(1)), float(cm.group(2))
            if ys >= 780:
                status.append(txt)
            elif xs >= 1050:
                props.append(f"{role}: {txt}")
    return tree_str, status, props

def inspect_doc(which: str, root: Path, doc_name: str, select_row: str):
    tag = f"{which}_{doc_name.replace('.solid', '')}"
    src = DOCS / doc_name
    copy = DIR / f"win_open_{tag}.solid"
    copy.write_bytes(src.read_bytes())
    w = AppWin(root, copy, tag)
    try:
        w.wait_ready()
        w.select_row(select_row)
        ui = w.wait_settled_with_measure()
        (DIR / f"ui_{tag}.txt").write_text(ui)
        tree_str, status, props = extract_summary(ui)
        print(f"=== {tag} (selected {select_row}) ===")
        print(f"  TREE: {tree_str}")
        print(f"  STATUS: {' | '.join(status)}")
        print(f"  PROPS:")
        for p in props:
            print(f"    {p}")
    finally:
        ended = w.quit_clean()
        print(f"  WINDOW ENDED: {ended}")

def edit_roundtrip():
    tag = "trial_edit"
    src = DOCS / "doc2_lean_shell.solid"
    copy = DIR / "win_edit_doc2.solid"
    copy.write_bytes(src.read_bytes())
    w = AppWin(TRIAL, copy, tag)
    try:
        w.wait_ready()
        w.select_row("Shell 1")
        ui0 = w.wait_settled_with_measure("3410.75 mm3")
        t0, s0, p0 = extract_summary(ui0)
        print(f"=== EDIT INITIAL (Shell 1) ===")
        print(f"  TREE: {t0}\n  STATUS: {' | '.join(s0)}\n  PROPS: {p0}")

        # Edit Sketch 1 dimension: 40 -> 50
        w.select_row("Sketch 1")
        w.press("Edit Sketch")
        wait(w.ui, lambda u: "Finish Sketch" in u, "Edit Sketch mode")
        # Find the 40 mm dimension row button
        ui_sk = w.ui()
        (DIR / "ui_edit_sketch.txt").write_text(ui_sk)
        m_dim = re.search(r'button "([^"]*40 mm[^"]*)"', ui_sk)
        assert m_dim, f"could not find 40 mm dimension button in sketch UI"
        dim_btn = m_dim.group(1)
        w.press(dim_btn)
        wait(w.ui, lambda u: 'text_field ="40"' in u, "dimension value field = 40")
        # Find which text_field nth has "40"
        all_tf = w.rc("ui", "find", "role=text_field")
        nth_40 = None
        for idx, ln in enumerate(all_tf.splitlines()):
            if 'text_field ="40"' in ln:
                nth_40 = idx
                break
        assert nth_40 is not None, f"no text_field=40 in:\n{all_tf}"
        w.enter_field_checked(nth_40, "50")
        wait(w.ui, lambda u: "50 mm" in u, "dimension updated to 50 mm")
        w.press("Finish Sketch")
        wait(w.ui, lambda u: "Edit Sketch" in u or 'button "Shell 1"' in u, "finished sketch")

        w.select_row("Shell 1")
        ui1 = wait(
            w.ui,
            lambda u: "mm3" in u and "3410.75 mm3" not in u and "checking exact geometry" not in u and "building" not in u and "updating..." not in u,
            "rebuilt Shell 1 after width 40->50"
        )
        t1, s1, p1 = extract_summary(ui1)
        (DIR / "ui_edit_after.txt").write_text(ui1)
        print(f"=== EDIT AFTER 40->50 (Shell 1) ===")
        print(f"  TREE: {t1}\n  STATUS: {' | '.join(s1)}\n  PROPS: {p1}")

        # Undo
        w.press("Undo")
        w.select_row("Shell 1")
        ui_undo = w.wait_settled_with_measure("3410.75 mm3")
        tu, su, pu = extract_summary(ui_undo)
        print(f"=== AFTER UNDO (Shell 1) ===")
        print(f"  TREE: {tu}\n  STATUS: {' | '.join(su)}\n  PROPS: {pu}")

        # Redo
        w.press("Redo")
        w.select_row("Shell 1")
        # Extract the exact measure string from p1
        m1 = [x for x in p1 if "mm3" in x][0].split(": ", 1)[1]
        ui_redo = w.wait_settled_with_measure(m1)
        tr, sr, pr = extract_summary(ui_redo)
        print(f"=== AFTER REDO (Shell 1) ===")
        print(f"  TREE: {tr}\n  STATUS: {' | '.join(sr)}\n  PROPS: {pr}")

        # Save to its existing path
        before_save = copy.read_bytes()
        w.press("Save")
        wait(lambda: copy.read_bytes(), lambda b: b != before_save, "saved file bytes changed")
        print(f"  SAVED: {copy} ({len(before_save)} -> {len(copy.read_bytes())} bytes)")
    finally:
        ended = w.quit_clean()
        print(f"  WINDOW ENDED (edit): {ended}")

    # Reopen in a fresh hidden window
    w2 = AppWin(TRIAL, copy, "trial_edit_reopen")
    try:
        w2.wait_ready()
        w2.select_row("Shell 1")
        ui_re = w2.wait_settled_with_measure(m1)
        tre, sre, pre = extract_summary(ui_re)
        (DIR / "ui_edit_reopen.txt").write_text(ui_re)
        print(f"=== AFTER REOPEN (Shell 1) ===")
        print(f"  TREE: {tre}\n  STATUS: {' | '.join(sre)}\n  PROPS: {pre}")
        assert pre == pr, f"Reopen props differ from Redo props:\n  redo:   {pr}\n  reopen: {pre}"
        print("  REOPEN MATCH: EXACT WORD-FOR-WORD MATCH")
    finally:
        ended2 = w2.quit_clean()
        print(f"  WINDOW ENDED (reopen): {ended2}")

if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else "all"
    if mode in ("inspect", "all"):
        for doc_name, row in [
            ("doc1_sq20.solid", "Loft 1"),
            ("doc2_lean_shell.solid", "Shell 1"),
            ("doc3_l10_shell.solid", "Shell 1"),
        ]:
            inspect_doc("trial", TRIAL, doc_name, row)
            inspect_doc("base", BASE, doc_name, row)
    if mode in ("edit", "all"):
        edit_roundtrip()
