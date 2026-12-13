# v0.34, the bar: a status of two or three lines is painted over the bottom of the view, and the view
# keeps its rectangle and answers under it (N-272). Run by demos/v0.34.sh with the root and output folder.
#   (a) with statuses of one, two and three lines, the view's rectangle is the same, and the same two
#       window points pick the same two things: the front face in the middle of the view, and the
#       box's edge in the strip the further lines cover;
#   (b) a pointer move on the covered strip names the edge under it, and a second move at the same
#       point names it again: the tip the first brought, which covers the point, changes nothing;
#   (c) a click on the covered strip picks the edge, and the receipt says so.
import contextlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])
root, out = (Path(p).resolve() for p in sys.argv[1:])
app = root / 'target/release/solid'
remote = app.with_name('solid-remote')
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x900@1')

def wait(read, accept, description):
    deadline = time.monotonic() + HANG_SECONDS
    while True:
        value = read()
        if accept(value):
            return value
        if time.monotonic() >= deadline:
            raise AssertionError(f'{description}: {value}')
        time.sleep(.06)

class Window:
    def remote(self, *args):
        return subprocess.run([remote, str(self.process.pid), *args], text=True, capture_output=True, timeout=HANG_SECONDS)

    def rc(self, *args):
        result = self.remote(*args)
        result.check_returncode()
        assert 'Refused' not in result.stdout, (args, result.stdout)
        return result.stdout

    def ui(self):
        return self.rc('ui')

    def expect(self, text):
        return wait(self.ui, lambda tree: text in tree, text)

    def press(self, name, role='button', action='press'):
        self.expect(f'{role} "{name}"')
        assert 'handled:' in self.rc('ui', 'act', f'q=role={role} name="{name}"', action, 'wait=1'), name

    def key(self, name):
        self.rc('key', f'c={name}', 'wait=1')

    def select(self, name):
        self.press(name)
        self.expect(f'text_field ="{name}"')

    def choice(self, button, entry):
        self.press(button)
        self.press(entry, 'menu_item')

    def field(self, index, text, enter=False):
        node = self.rc('ui', 'find', 'role=text_field', f'nth={index}')
        match = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        assert match, node
        assert 'handled:' in self.rc('ui', 'type', f'node={match[1]}', f't={text}', 'from=0', f'to={len(match[2] or "")}')
        if enter:
            self.key('ReturnKey')

    def point(self, u, v):
        # Coordinates in the 200 mm field of a new sketch, or the same screen
        # offsets in model view, where this is used for a face click.
        node = self.rc('ui', 'find', 'role=canvas')
        x, y, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
        scale = min(width, height) / 200
        at = (f'x={round(x + width/2 + u*scale)}', f'y={round(y + height/2 - v*scale)}')
        for kind in ('move', 'click'):
            self.rc('mouse', f'k={kind}', *at, 'wait=1')

    def line(self, a, b):
        self.press('Line')
        self.point(*a)
        self.point(*b)
        self.key('Escape')

    def frame(self, name):
        path = out / (name + '.png')
        self.rc('grab', f'out={path}')
        assert path.stat().st_size > 1000

    def save(self):
        self.press('Save')
        self.expect('Saved ' + str(self.path))
        return json.loads(self.path.read_text())

    def volume(self, volume):
        def exact_at_volume(tree):
            found = re.search(r'mm, volume ([0-9.]+) mm3', tree)
            return found and abs(float(found[1]) - volume) < .002 and 'checking exact geometry' not in tree
        wait(self.ui, exact_at_volume, f'exact volume {volume} mm3')

    def at(self, dx, dy):
        # A point of the view at this offset from its middle, in layout points. The window is
        # 1320 x 900 and the part is fitted when the file opens, so the offsets are fixed.
        node = self.rc('ui', 'find', 'role=canvas')
        x, y, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
        return x + width // 2 + dx, y + height // 2 + dy

    def click(self, at):
        self.rc('click', f'x={at[0]}', f'y={at[1]}', 'wait=1')

@contextlib.contextmanager
def opened(label, items=()):
    window = Window()
    window.path = out / (label + '.solid')
    window.path.write_text(json.dumps(dict(format='solid-document', version=10, units='mm',
                                           next_id=len(items)+1, items=list(items))))
    with (out / (label + '.log')).open('w') as sink:
        window.process = subprocess.Popen([app, '--remote', window.path], env=env, stdout=sink, stderr=sink)
        def ready():
            if window.process.poll() is not None:
                raise AssertionError(f'{label} exited during launch')
            return window.remote('ui')
        try:
            wait(ready, lambda result: result.returncode == 0 and '3D view' in result.stdout, label)
            yield window
        finally:
            if window.process.poll() is None:
                window.rc('quit')
                window.process.wait(timeout=HANG_SECONDS)
            assert window.process.poll() == 0, label

def item(i, name, position=(0, 0, 0), **geometry):
    return dict(id=i, name=name, position=position, rotation=(0, 0, 0),
                color=(138, 160, 186), visible=True, **geometry)


STATUS = re.compile(r'static_text "(.*)" (-?\d+),(-?\d+) (\d+)x(\d+)')
EDGE = re.compile(r'Under the pointer: Box 1 (edge \([^)]*\))')

def rect(node):
    return tuple(map(int, re.search(r'(-?\d+),(-?\d+) (\d+)x(\d+)', node).groups()))

def canvas(w):
    return rect(w.rc('ui', 'find', 'role=canvas'))

WINDOW = re.compile(r'window "[^"]*"(?: [a-z,]+)? (\d+),(\d+) (\d+)x(\d+)')

def status(w):
    # The text and the place of the status: its lines are read from its height, about 19.5
    # points a line (one line is 20 points high, two 39, three 58). What is read is shown: the
    # label lies inside the window (review AS's second read: a label off the window is read too).
    node = w.rc('ui', 'find', 'path=status', 'state=visible')
    found = STATUS.search(node)
    assert found, node
    text, x, y, width, height = found[1], *map(int, found.groups()[1:])
    wx, wy, ww, wh = map(int, WINDOW.search(w.rc('ui', 'find', 'role=window')).groups())
    assert wx <= x and wy <= y and x + width <= wx + ww and y + height <= wy + wh, ('the status is off the window', node)
    return text, (x, y, width, height), round(height / 19.5)

def settle(w):
    w.rc('settled')

def lines_of(w, count):
    return wait(lambda: status(w), lambda s: s[2] == count, f'a status of {count} lines')

def covered(place, at):
    x, y, width, height = place
    return x <= at[0] < x + width and y <= at[1] < y + height

def rename(w, current, name):
    # The tree's row selects the item; its name field reads the name cut to forty letters, so
    # the field's whole text is replaced by the length of the name the script gave it.
    w.press(current)
    w.expect(f'text_field ="{current[:30]}')
    node = w.rc('ui', 'find', 'role=text_field', 'nth=0')
    field = re.search(r'#([a-f0-9]+) text_field ="', node)
    assert field and current[:30] in node, node
    assert 'handled:' in w.rc('ui', 'type', f'node={field[1]}', f't={name}', 'from=0', f'to={len(current)}')
    w.key('ReturnKey')
    w.expect(f'button "{name}"')
    settle(w)
    text = status(w)[0]
    assert text == f'Renamed to {name}', text
    return name

with opened('bar-over-view', [item(1, 'Box 1', shape=dict(type='box', width=100., height=60., depth=40.))]) as w:
    w.select('Box 1')
    w.volume(240000)
    w.press('Iso')
    w.press('Fit')
    x, y, width, height = view = canvas(w)
    w.rc('mouse', 'k=scroll', f'x={x + width // 2}', f'y={y + height // 2}', 'dy=-600', 'wait=1')
    settle(w)
    middle = (x + width // 2, y + height // 2)
    # An edge of the box runs down off the bottom of the view; it is found on a line four points
    # above the view's bottom, inside the strip a second line of the status covers (its top is 6
    # points above the view's bottom, with one line's ink on the tag's rows), and well
    # inside the status's width (a status of two lines ends 1307 points from the window's left).
    strip_y = y + height - 4
    w.press('Fillet')
    w.expect('Fillet: click the edges')
    edge = None
    for at_x in range(x + 4, 880, 3):
        w.rc('mouse', 'k=move', f'x={at_x}', f'y={strip_y}', 'wait=1')
        settle(w)
        found = EDGE.search(status(w)[0])
        if found:
            edge, edge_name = (at_x + 1, strip_y), found[1]
            break
    assert edge, f'no edge on the line y={strip_y} of the view {view}'
    w.key('Escape')
    w.rc('mouse', 'k=move', f'x={middle[0]}', f'y={middle[1]}', 'wait=1')
    w.expect('Fillet cancelled')
    print(f'ok  the view {view}, the {edge_name} under {edge}', flush=True)

    # (a) One, two and three lines: the same rectangle, the same two picks. A status of one line
    # has the bar's line before the hint (N-283, 2), so a receipt of two lines is longer than
    # the whole line, about 193 letters at 1320 wide, and one of three longer than two.
    name = 'Box 1'
    for count, words in ((1, 'Bracket'), (2, ' '.join(['Mounting'] * 24)), (3, ' '.join(['Mounting'] * 44))):
        for target, at in (('middle', middle), ('strip', edge)):
            name = rename(w, name, f'{words} {target}')
            said = f'Selected the front of {name}' if target == 'middle' else f'Selected {name} {edge_name}'
            text, place, lines = lines_of(w, count)
            assert canvas(w) == view, (count, canvas(w), view)
            if count > 1:
                assert place[1] < y + height, ('the status covers the bottom of the view', place, view)
                if target == 'strip':
                    assert covered(place, edge), ('the strip point is under the further lines', place, edge)
                    if count == 3:
                        w.frame('status-three-lines')
            w.click(at)
            w.expect(f'static_text "{said}"')
            assert canvas(w) == view, (count, target, canvas(w), view)
        print(f'ok  (a) a status of {count} line(s): the view {view}; the middle picked the front, the strip the edge', flush=True)

    # (b) Hover on the covered strip: the same target and the same status twice, and the view
    # answers a move under the tip's lines: off the edge, on the face beside it, the tip names
    # the face, and back on the edge it names the edge again.
    w.press(name)
    w.press('Fillet')
    w.expect('Fillet: click the edges')
    beside = (edge[0] + 40, edge[1])
    def move(at):
        w.rc('mouse', 'k=move', f'x={at[0]}', f'y={at[1]}', 'wait=1')
        settle(w)
        return status(w)
    first = move(edge)
    text, place, lines = first
    assert text.startswith(f'Under the pointer: {name} {edge_name}. '), text
    assert lines >= 2 and covered(place, edge) and covered(place, beside), ('the tip covers the strip', place, edge, beside)
    assert move(edge) == first, 'a second move at the same point'
    off = move(beside)
    assert off[0].startswith(f'Under the pointer: the front of {name}, a face'), ('a move under the tip, off the edge', off)
    assert move(edge) == first, 'back on the edge'
    assert canvas(w) == view, (canvas(w), view)
    print(f'ok  (b) moves at {edge} under a tip of {lines} lines named its edge each time; at {beside} it named the face', flush=True)

    # (c) A click on the covered strip picks the edge, and the receipt says so.
    w.click(edge)
    w.expect(f'Picked: {name} {edge_name}')
    assert canvas(w) == view, (canvas(w), view)
    w.key('Escape')
    print(f'ok  (c) a click at {edge} under the tip picked the edge', flush=True)

    # (d) The receipt has the first claim on the bar's line (N-283, 2): the front picked under
    # the long name gives a long hint ("Flat face of ..."), and the receipt is shown, on the
    # window, from its first words.
    w.expect('Fillet cancelled')
    w.click(middle)
    w.expect(f'static_text "Selected the front of {name}')
    text, place, lines = status(w)
    assert text.startswith(f'Selected the front of {name[:40]}'), text
    hint = w.rc('ui', 'find', 'path=hint')
    print(f'ok  (d) the receipt in {lines} lines at {place}; the hint: {hint.splitlines()[0][:120]}', flush=True)
