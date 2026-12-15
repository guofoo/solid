"""Driver for the hidden Solid window (dimvalue1, stage 1 measurement).

Only hidden windows, private data and lock folders, ended with the remote `quit`.
"""
import json, os, re, subprocess, time

W = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewP"
APP = W + "/target/release/solid"
REMOTE = W + "/target/release/solid-remote"
D = "/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1"
HANG = int(open(W + "/tools/gate/hang-seconds").read().strip() or "60")

# A new sketch on an empty document: the view is 231,121 838x658; the plane is 200 mm high
# around its origin at the view's centre, v up.
CX, CY, MM = 231 + 838 / 2, 121 + 658 / 2, 658 * 0.005


def px(u, v):
    return round(CX + u * MM, 1), round(CY - v * MM, 1)


class App:
    def __init__(self, path, tag):
        self.path = path
        self.log = f"{D}/logs/{tag}.log"
        os.makedirs(f"{D}/logs", exist_ok=True)
        env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=f"{D}/{os.environ.get('DV_DATA', 'data')}", SOLID_LOCK_DIR=f"{D}/{os.environ.get('DV_LOCKS', 'locks')}")
        self.proc = subprocess.Popen([APP, "--remote", path], stdout=open(self.log, "w"), stderr=subprocess.STDOUT,
                                     env=env, start_new_session=False)
        self.pid = None
        end = time.time() + HANG
        while time.time() < end and self.pid is None:
            m = re.search(r"\[makepad-remote\] pid=(\d+)", open(self.log).read())
            if m:
                self.pid = m.group(1)
            else:
                time.sleep(0.05)
        if self.pid is None:
            raise RuntimeError("waited for the remote pid line")
        end = time.time() + HANG
        while time.time() < end:
            if ' window "' in self.rc("ui", "find", "role=window"):
                break
            time.sleep(0.05)
        else:
            raise RuntimeError("waited for the window")

    def rc(self, *args):
        r = subprocess.run([REMOTE, self.pid, *args], capture_output=True, text=True, timeout=HANG)
        return r.stdout + r.stderr

    def click(self, x, y, **mods):
        extra = [f"{k}=1" for k, v in mods.items() if v]
        if extra:
            return self.rc("mouse", "k=click", f"x={x}", f"y={y}", *extra, "wait=1")
        return self.rc("click", f"x={x}", f"y={y}", "wait=1")

    def dblclick(self, x, y):
        return self.rc("mouse", "k=dblclick", f"x={x}", f"y={y}", "wait=1")

    def at(self, u, v, **mods):
        return self.click(*px(u, v), **mods)

    def key(self, code, **mods):
        extra = [f"{k}=1" for k, v in mods.items() if v]
        return self.rc("key", f"c={code}", *extra, "wait=1")

    def text(self, t):
        return self.rc("key", f"t={t}", "wait=1")

    def ui(self):
        return self.rc("ui")

    def node(self, name, role="button"):
        for line in self.ui().splitlines():
            m = re.match(r'\s*#\w+ ' + role + r' "' + re.escape(name) + r'" \S+ (\d+),(\d+) (\d+)x(\d+)', line)
            if m:
                x, y, w, h = map(int, m.groups())
                return x + w / 2, y + h / 2
        return None

    def press(self, name):
        c = self.node(name)
        if c is None:
            raise RuntimeError(f"no button {name!r}")
        return self.click(*c)

    def settle(self):
        end = time.time() + HANG
        while time.time() < end:
            out = self.rc("settled")
            if '"settled":true' in out:
                return True
            time.sleep(0.05)
        return False

    def look(self):
        u = self.ui()
        lines = u.splitlines()
        bar = ""
        for l in lines:
            m = re.match(r'\s*#1da static_text "(.*)" \d+,\d+ ', l)
            if m:
                bar = m.group(1)
        fm = re.search(r"focus (#\w+)\s*$", u.strip())
        focus_id = fm.group(1) if fm else None
        focus = ""
        if focus_id:
            for l in lines:
                if l.strip().startswith(focus_id + " "):
                    focus = l.strip()
        size = ""
        for i, l in enumerate(lines):
            if 'static_text "Size"' in l and i + 1 < len(lines):
                m = re.search(r'text_field (="[^"]*")?', lines[i + 1])
                size = (m.group(1) or '=""')[1:] if m else ""
        panel, on = [], False
        for l in lines:
            if 'static_text "Properties"' in l:
                on = True
                continue
            if 'canvas "3D view"' in l:
                on = False
            if on:
                panel.append(l.strip())
        value = None
        for i, l in enumerate(panel):
            if 'static_text "Value"' in l and i + 1 < len(panel):
                m = re.search(r'text_field ="([^"]*)" (\S+)(?: sel=(\S+))?', panel[i + 1])
                if m:
                    value = {"text": m.group(1), "focused": "focused" in m.group(2), "sel": m.group(3)}
        # The Properties' picked line: the static text after the state line.
        rows = [re.sub(r"^#\w+ ", "", l) for l in panel]
        ids = {}
        for i, l in enumerate(lines):
            if 'static_text "Size"' in l and i + 1 < len(lines):
                ids[lines[i + 1].split()[0]] = "Size"
            if 'static_text "Value"' in l and i + 1 < len(lines):
                ids[lines[i + 1].split()[0]] = "Value"
            if 'static_text "Name"' in l and i + 1 < len(lines):
                ids[lines[i + 1].split()[0]] = "Name"
        label = ids.get(focus_id) or short_focus(focus)
        return {"bar": bar, "focus": label, "size": size, "value": value, "panel": rows}

    def save(self):
        before = self.look()["bar"]
        self.press("Save")
        end = time.time() + HANG
        while time.time() < end:
            b = self.look()["bar"]
            if "Saved" in b:
                return b
            time.sleep(0.05)
        return "(no Saved in the bar) " + self.look()["bar"]

    def quit(self):
        self.rc("quit")
        end = time.time() + HANG
        while time.time() < end:
            if self.proc.poll() is not None:
                return True
            time.sleep(0.05)
        return False


def short_focus(line):
    if not line:
        return "(none)"
    m = re.match(r'#\w+ (\w+)(?: "([^"]*)")?(?: ="([^"]*)")?', line)
    if not m:
        return line
    role, name, text = m.groups()
    if role == "canvas":
        return "canvas"
    if role == "text_field":
        sel = re.search(r"sel=(\S+)", line)
        return f"text_field[{text}]" + (f" sel={sel.group(1)}" if sel else "") + f" @{line.split()[-2] if False else ''}".rstrip(" @")
    return f"{role} {name or ''}".strip()


def sketch_constraints(path, name="Sketch 1"):
    doc = json.load(open(path))
    for it in doc["items"]:
        if it.get("name") == name and "sketch" in it:
            return it["sketch"]["constraints"]
    return None
