"""Check the release app via its local Makepad endpoint and its own AppKit controls."""
import contextlib
import json
import math
import os
from pathlib import Path
import re
import signal
import struct
import subprocess
import sys
import time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])
out = Path(sys.argv[1]).resolve()
stock = Path("target/release/solid").resolve()
remote = stock.with_name("solid-remote")
bracket = out / "bracket.solid"
original = bracket.read_bytes()
run = 0


def stop_on_signal(number, _frame):
    raise SystemExit(128 + number)


signal.signal(signal.SIGTERM, stop_on_signal)


def until(predicate, description):
    deadline = time.monotonic() + HANG_SECONDS
    while time.monotonic() < deadline:
        if predicate():
            return
        time.sleep(0.05)
    raise AssertionError(description)


class Window:
    def __init__(self, process, log):
        self.process = process
        self.log = log

    def rc(self, *args, check=True):
        return subprocess.run([remote, str(self.process.pid), *args], capture_output=True,
                              text=True, timeout=HANG_SECONDS, check=check).stdout

    def trace_since(self, offset):
        with self.log.open("rb") as log:
            log.seek(offset)
            return log.read().decode(errors="replace")

    def tree(self):
        return self.rc("ui")

    def expect(self, role, text):
        needle = f'{role} "{text}"'
        until(lambda: needle in self.rc("ui", "find", f"role={role}"), needle)

    def status(self, text):
        self.expect("static_text", text)

    def title(self, name, dirty=False):
        self.expect("window", name + (" *" if dirty else "") + " - Solid")

    def items(self):
        lines = self.tree().splitlines()
        for index, line in enumerate(lines):
            if " list " in line:
                depth = len(line) - len(line.lstrip())
                names = []
                for row in lines[index + 1:]:
                    if len(row) - len(row.lstrip()) <= depth:
                        break
                    match = re.search(r' button "([^"]+)"', row)
                    if match:
                        names.append(match[1])
                return names
        raise AssertionError("No object list in the window")

    def press(self, name):
        result = self.rc("ui", "act", f'q=role=button name="{name}"', "press")
        assert result.startswith("handled:"), (name, result)

    def control(self, name):
        control = out / "control"
        pending = out / "control.tmp"
        pending.write_text(name)
        pending.rename(control)
        until(lambda: not control.exists(), "AppKit driver did not take " + name)

    def panel(self, button, answer, status):
        expected = {"Save": "NSSavePanel (Save the document)", "Save As": "NSSavePanel (Save the document)",
                    "Open": "NSOpenPanel (Open a Solid document)", "Export STL": "NSSavePanel (Export STL)",
                    "Export STEP": "NSSavePanel (Export STEP)", "Import STEP": "NSOpenPanel (Import STEP)"}
        offset = self.log.stat().st_size
        self.control(answer)
        self.press(button)
        # The driver cancels even unexpected panels. Cleanup quits the app on a timeout.
        until(lambda: "check: panel " in self.trace_since(offset), button + " panel did not appear")
        until(lambda: "check: panel gone" in self.trace_since(offset), button + " panel still open")
        trace = self.trace_since(offset)
        assert "check: panel " + expected[button] in trace, trace
        if answer != "cancel":
            assert "check: substitute picker result " + answer in trace, trace
        self.status(status)

    def exited(self):
        assert self.process.wait(timeout=HANG_SECONDS) == 0, self.log.read_text()


@contextlib.contextmanager
def app(file, executable=None):
    global run
    run += 1
    log = out / f"app-{run}.log"
    (out / "control").unlink(missing_ok=True)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_HAL_BACKEND="metal",
               SOLID_DIALOG_CHECK_DIR=str(out))
    with log.open("w") as sink:
        process = subprocess.Popen([executable or out / "solid-check", "--remote", file],
                                   cwd=out, env=env, stdout=sink, stderr=subprocess.STDOUT)
    window = Window(process, log)
    try:
        until(lambda: f"[makepad-remote] pid={process.pid} " in log.read_text(), "No remote endpoint")
        window.title(file.name)
        yield window
    finally:
        # Native input can briefly make Makepad decline a remote quit while the user
        # is considered active. Retry only for this process, then reap and check it.
        def stopped():
            if process.poll() is None:
                window.rc("quit", check=False)
            return process.poll() is not None

        until(stopped, f"PID {process.pid} did not exit")
        window.exited()


def validate_stl(data):
    count, = struct.unpack_from("<I", data, 80)
    assert count and len(data) == 84 + 50 * count
    for triangle in struct.iter_unpack("<12fH", data[84:]):
        assert all(math.isfinite(value) for value in triangle[:12])
    return count


with app(bracket) as w:
    w.status("Opened bracket.solid")
    names = w.items()
    expected_names = [i["name"] for i in json.loads(original)["items"]]
    assert sorted(names) == sorted(expected_names), names
    check = w.rc("ui", "oscheck")
    assert "oscheck macos" in check and "mismatches=0 " in check, check
    print(check.splitlines()[0])

    w.press("New")
    w.title("Untitled")
    w.panel("Open", "cancel", "Open cancelled")
    assert w.items() == []
    w.press("Box")
    w.press("Open")
    w.status("This document has unsaved changes. Click Open again to discard them")
    w.title("Untitled", dirty=True)
    assert w.items() == ["Box 1"]
    w.panel("Open", "cancel", "Open cancelled")
    w.title("Untitled", dirty=True)
    assert w.items() == ["Box 1"]
    w.press("Open")
    w.status("This document has unsaved changes. Click Open again to discard them")
    w.panel("Open", bracket.name, "Opened bracket.solid")
    w.title(bracket.name)
    assert w.items() == names

    w.press("New")
    w.title("Untitled")
    w.panel("Open", bracket.name, "Opened bracket.solid")
    w.title(bracket.name)
    assert w.items() == names
    w.rc("grab", f"out={out / 'opened.png'}")
    print("PASS Open, Cancel and dirty Open")

    w.panel("Save As", "cancel", "Save cancelled")
    w.title(bracket.name)
    assert w.items() == names
    copy = out / "copy.solid"
    w.panel("Save As", "copy", f"Saved {copy}")
    w.title(copy.name)
    assert json.loads(copy.read_bytes()) == json.loads(original)

    w.panel("Export STL", "cancel", "STL export cancelled")
    w.title(copy.name)
    assert not list(out.glob("*.stl"))
    target = out / "bracket.stl"
    w.panel("Export STL", target.name, f"Exported 1 body to {target}")
    cli = out / "cli.stl"
    subprocess.run([stock, "--export-stl", cli, bracket], cwd=out, check=True)
    data = target.read_bytes()
    assert data == cli.read_bytes()
    print(f"PASS STL, {validate_stl(data)} finite binary facets, byte-identical to CLI")

    w.panel("Export STEP", "cancel", "STEP export cancelled")
    assert not list(out.glob("*.step"))
    step = out / "bracket.step"
    w.panel("Export STEP", step.name, f"Exported 1 body to {step}")
    cli_step = out / "cli.step"
    subprocess.run([stock, "--export-step", cli_step, bracket], cwd=out, check=True)
    # FILE_NAME includes the UTC time of each export.
    assert step.read_bytes().split(b"\nDATA;")[1] == cli_step.read_bytes().split(b"\nDATA;")[1]
    reader = Path(__file__).resolve().parents[2] / "crates/engine/tests/step_readback/check.py"
    subprocess.run([sys.executable, "-B", reader, step], check=True)
    print("PASS STEP, closed exact bracket, same geometry as CLI")

    # A bare reply cannot authorize replacement of a different pathname.
    keep = b"keep this file"
    for button, suffix in (("Save As", "solid"), ("Export STL", "stl"), ("Export STEP", "step")):
        collision = out / f"occupied.{suffix}"
        collision.write_bytes(keep)
        reason = f"{collision.name} already exists. Choose its full name to replace it."
        w.panel(button, "occupied", reason)
        assert collision.read_bytes() == keep
        w.title(copy.name)
    print("PASS inferred suffix never overwrites an existing document, STL or STEP")

    w.press("New")
    w.press("Box")
    w.title("Untitled", dirty=True)
    w.panel("Save", "cancel", "Save cancelled")
    w.title("Untitled", dirty=True)
    assert w.items() == ["Box 1"]
    new = out / "new.solid"
    w.panel("Save", "new", f"Saved {new}")
    w.title(new.name)
    assert not (out / "new").exists()
    box = json.loads(new.read_bytes())
    assert [i["name"] for i in box["items"]] == ["Box 1"]

with app(copy, stock) as w:
    w.status("Opened copy.solid")
    assert w.items() == names

with app(copy) as w:
    w.status("Opened copy.solid")
    w.panel("Import STEP", "cancel", "STEP import cancelled")
    assert w.items() == names
    w.panel("Import STEP", step.name, "Imported 1 body from bracket.step")
    w.title("Untitled", dirty=True)
    assert w.items() == ["Chamfer 1"]
    imported = out / "imported.solid"
    w.panel("Save As", imported.name, f"Saved {imported}")
    w.title(imported.name)
    assert "MANIFOLD_SOLID_BREP" in json.loads(imported.read_text())["items"][0]["imported_step"]
    print("PASS Import STEP, Cancel, substitute selection and native Save As")

with app(new) as w:
    w.status("Opened new.solid")
    assert w.items() == ["Box 1"]
    w.press("Sphere")
    w.panel("Save As", "cancel", "Save cancelled")
    w.title(new.name, dirty=True)
    assert json.loads(new.read_bytes()) == box
    replacement = out / "replacement.solid"
    replacement.write_bytes(original)
    w.panel("Save As", replacement.name, f"Saved {replacement}")
    w.title(replacement.name)
    assert json.loads(new.read_bytes()) == box
    updated = json.loads(replacement.read_bytes())
    assert updated["items"][:1] == box["items"] and len(updated["items"]) == 2

with app(replacement) as w:
    assert w.items() == ["Box 1", "Sphere 1"]
    w.press("New")
    w.press("Cylinder")
    w.title("Untitled", dirty=True)
    w.panel("Save", replacement.name, f"Saved {replacement}")
    w.title(replacement.name)
    assert [i["name"] for i in json.loads(replacement.read_bytes())["items"]] == ["Cylinder 1"]

with app(replacement, stock) as w:
    assert w.items() == ["Cylinder 1"]
print("PASS Save As, Save on new, suffix, replacement and restart")

# Keep the Open worker reading a local pipe until all three quit paths have
# answered. Closing the writer in finally releases it even if a check fails.
with app(bracket) as w:
    fifo = out / "pending.solid"
    os.mkfifo(fifo)
    pipe = os.open(fifo, os.O_RDWR | os.O_NONBLOCK)
    try:
        w.panel("Open", fifo.name, "Opening ...")
        for command in ("cmd-q", "menu", "close"):
            offset = w.log.stat().st_size
            w.control(command)
            evidence = "asked to close (windowShouldClose:)" if command == "close" else "Cx::cancel_quit"
            until(lambda: evidence in w.trace_since(offset), f"{command} during Open")
            w.status("Opening ...")
        assert os.write(pipe, original) == len(original)
    finally:
        os.close(pipe)
    w.status("Opened pending.solid")
    assert w.items() == names
    fifo.unlink()
print("PASS Cmd-Q, menu Quit and close during Open")

for command, evidence in (("cmd-q", 'key down "q" (code 12) +cmd'),
                          ("menu", "check: perform menu item Quit Solid\n"),
                          ("close", "asked to close (windowShouldClose:)")):
    for dirty in (False, True):
        with app(bracket) as w:
            w.status("Opened bracket.solid")
            if dirty:
                w.press("Box")
                w.title(bracket.name, dirty=True)
                before = w.items()
                w.control(command)
                if command == "close":
                    w.status("Save changes before closing?")
                else:
                    w.status("This document has unsaved changes. Close again to discard them")
                w.title(bracket.name, dirty=True)
                assert w.items() == before and bracket.read_bytes() == original
            if dirty and command == "close":
                w.rc("ui", "act", 'q=role=button name="Do Not Save"', "press", check=False)  # the window closes
            else:
                w.control(command)
            w.exited()
            trace = w.log.read_text()
            assert trace.count(evidence) == 1 + int(dirty and command != "close"), trace
            if command != "close":
                assert trace.count("asked to quit (applicationShouldTerminate:)") == 1 + int(dirty), trace
            assert "[makepad-remote] remote quit" not in trace
        print("PASS", command, "dirty" if dirty else "clean")
assert bracket.read_bytes() == original
