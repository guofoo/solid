"""Reviewer U's driver for a hidden Solid window. Usage: drv.py <which> <cmd>...
which = branch|main (app.log in hand/<which>/ names the pid)."""
from pathlib import Path
import subprocess, sys, re, time
R = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/replay')
REMOTE = {'branch': '/Users/edwardtan/git/solid-new/.worktrees/reviewA/target/release/solid-remote',
          'main': '/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid-remote',
          'mainK': '/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-b9f1f85e/solid-remote'}
HANG = float(Path('/Users/edwardtan/git/solid-new/.worktrees/reviewA/tools/gate/hang-seconds').read_text())
which = sys.argv[1]
_end = time.monotonic() + HANG
while not (m := re.search(r'\[makepad-remote\] pid=(\d+)', (R / 'hand' / which / 'app.log').read_text())):
    if time.monotonic() > _end: raise SystemExit('no pid line')
    time.sleep(0.2)
pid = m[1]

def rc(*args):
    r = subprocess.run([REMOTE['mainK' if which.startswith('mainK') else 'main' if which.startswith('main') else 'branch'], pid, *args], capture_output=True, text=True)
    return r.stdout + r.stderr

def ui(): return rc('ui')

def press(name):
    out = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    print('press', name, '->', out.strip()[:200], flush=True)

def field(old, value):
    tree = ui()
    rows = [l for l in tree.splitlines() if f'text_field ="{old}"' in l and 'offscreen' not in l]
    assert len(rows) == 1, rows
    node = re.search(r'#([a-f0-9]+)', rows[0])[1]
    rc('ui', 'type', f'node={node}', f't={value}', 'from=0', f'to={len(old)}')
    rc('key', 'c=ReturnKey', 'wait=1')
    print('field', old, '->', value, flush=True)

def expect(fragment):
    end = time.monotonic() + HANG
    while True:
        tree = ui()
        if fragment in tree:
            print('saw:', next(l.strip() for l in tree.splitlines() if fragment in l), flush=True)
            return
        if time.monotonic() > end:
            raise SystemExit(f'waiting for {fragment!r} ran out')

def expect_gone(fragment):
    end = time.monotonic() + HANG
    while fragment in ui():
        if time.monotonic() > end:
            raise SystemExit(f'waiting for {fragment!r} to go ran out')
    print('gone:', fragment, flush=True)

def menu(fragment):
    rows = [l for l in ui().splitlines() if 'menu_item' in l and fragment in l]
    assert len(rows) == 1, rows
    x, y, w, h = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', rows[0]).groups())
    rc('click', f'x={x+w//2}', f'y={y+h//2}', 'wait=1')
    print('menu', fragment, flush=True)

def report(*keys):
    keys = keys or ('Fillet 1', 'mm3', 'mm³', 'lost', 'stored point', 'boss stands', 'kernel', 'distance', 'edges', 'failed', 'Picked', 'triangle')
    for l in ui().splitlines():
        if any(k in l for k in keys):
            print('  |', l.strip()[:400], flush=True)

if __name__ == '__main__':
    for a in sys.argv[2:]:
        if a == 'ui': print(ui())
        elif a == 'report': report()
        elif a.startswith('report='): report(*a[7:].split('|'))
        elif a.startswith('field='): field(*a[6:].split(','))
        elif a.startswith('expect='): expect(a[7:])
        elif a.startswith('gone='): expect_gone(a[5:])
        elif a.startswith('menu='): menu(a[5:])
        elif a.startswith('rc='): print(rc(*a[3:].split(',')))
        elif a == 'settle': expect_gone('(checking)'); expect_gone('still being built'); expect_gone('Checking its edges')
        elif a.startswith('row='):
            # press the tree row whose name starts with this
            rows = [l for l in ui().splitlines() if re.search(r'button "' + re.escape(a[4:]) + r'( \(|")', l)]
            name = re.search(r'button "([^"]+)"', rows[-1])[1]
            press(name)
        elif a == 'status':
            for l in ui().splitlines():
                if '11,789' in l or 'Fillet 1' in l or '1083,' in l and 'static_text "' in l:
                    print('  |', l.strip()[:300], flush=True)
        else: press(a)
