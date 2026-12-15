#!/usr/bin/env python3
"""Review BG's driver: open a COPY of a document hidden in one build, read every row, make one
edit, save, quit. Usage:
  drive.py BUILD SRC OUTDIR [EDIT]
BUILD is p (port, reviewP) or m (main, v015). EDIT is 'ROW|LABEL|VALUE' (a Properties field
after the static text LABEL on row ROW) or 'auto' or 'none'. Writes OUTDIR/{initial,row-*,edit,
final}.txt, saved.solid, app.log, result.json."""
import json, os, re, shutil, subprocess, sys, time
from pathlib import Path

ROOTS = {'p': '/Users/edwardtan/git/solid-new/.worktrees/new/reviewP',
         'm': '/Users/edwardtan/git/solid-new/.worktrees/v015'}
S = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewBG')
HANG = 900
build, src, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
edit = sys.argv[4] if len(sys.argv) > 4 else 'auto'
width = os.environ.get('BG_WIDTH')
root = Path(ROOTS[build])
app, remote = root / 'target/release/solid', root / 'target/release/solid-remote'
out.mkdir(parents=True, exist_ok=True)
doc = out / (src.name[:-len('.unchecked')] if src.name.endswith('.unchecked') else src.name)
shutil.copyfile(src, doc)
data, locks = S / f'data-{build}', S / f'locks-{build}'
data.mkdir(exist_ok=True); locks.mkdir(exist_ok=True)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(data), SOLID_LOCK_DIR=str(locks))
result = {'build': build, 'doc': src.name, 'notes': []}

def rc(*args, check=True):
    r = subprocess.run([str(remote), str(proc.pid), *args], text=True, capture_output=True, timeout=HANG)
    if check and r.returncode != 0:
        raise RuntimeError(f'{args}: {r.stderr} {r.stdout}')
    return r.stdout

def ui():
    return rc('ui')

def quiet(label):
    """Settled, no 'checking exact geometry', and the tree unchanged over three reads."""
    deadline = time.monotonic() + HANG
    last, same = None, 0
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            raise RuntimeError(f'{label}: the app exited')
        st = json.loads(rc('settled').strip().splitlines()[-1])
        tree = ui()
        busy = (not st.get('settled')) or 'checking exact geometry' in tree or 'Checking' in tree
        if not busy and tree == last:
            same += 1
            if same >= 3:
                return tree
        else:
            same = 0
        last = tree
        time.sleep(0.4)
    raise RuntimeError(f'{label}: not quiet in {HANG} s')

def strip(tree):
    return '\n'.join(re.sub(r'#[0-9a-f]+ ', '', l) for l in tree.splitlines())

def rows(tree):
    """The tree's row buttons: inside the `list` node."""
    names, inside, depth = [], False, 0
    for l in tree.splitlines():
        ind = len(l) - len(l.lstrip())
        if re.match(r'\s*#[0-9a-f]+ list ', l):
            inside, depth = True, ind
            continue
        if inside:
            if ind <= depth:
                break
            m = re.match(r'\s*#([0-9a-f]+) button "(.*)" focusable', l)
            if m:
                names.append(m[2])
    return names

def press_row(name, tree):
    # The row's own node, found fresh in the list.
    ids = []
    inside, depth = False, 0
    for l in tree.splitlines():
        ind = len(l) - len(l.lstrip())
        if re.match(r'\s*#[0-9a-f]+ list ', l):
            inside, depth = True, ind; continue
        if inside:
            if ind <= depth: break
            m = re.match(r'\s*#([0-9a-f]+) button "(.*)" focusable', l)
            if m and m[2] == name: ids.append(m[1])
    if not ids:
        raise RuntimeError(f'row {name} not found')
    r = rc('ui', 'act', f'node={ids[0]}', 'press', 'wait=1')
    return r

def props(tree):
    lines = tree.splitlines()
    for i, l in enumerate(lines):
        if 'static_text "Properties"' in l:
            return '\n'.join(lines[i:])
    return ''

def field_after(tree, label):
    lines = tree.splitlines()
    pi = next((i for i, l in enumerate(lines) if 'static_text "Properties"' in l), 0)
    for i in range(pi, len(lines)):
        if re.search(r'static_text "%s"' % re.escape(label), lines[i]):
            for j in range(i + 1, min(i + 4, len(lines))):
                m = re.match(r'\s*#([0-9a-f]+) text_field ="([^"]*)"', lines[j])
                if m: return m[1], m[2]
    return None

AUTO = ['Depth', 'Width', 'Height', 'Radius', 'Diameter', 'Thickness', 'Size', 'Distance', 'Length', 'Angle']

with (out / 'app.log').open('w') as sink:
    args = [str(app), '--remote', str(doc)]
    proc = subprocess.Popen(args, env=env, stdout=sink, stderr=sink, cwd=str(out))
try:
    deadline = time.monotonic() + HANG
    while True:
        if proc.poll() is not None: raise RuntimeError('exited during launch')
        r = subprocess.run([str(remote), str(proc.pid), 'ui'], text=True, capture_output=True, timeout=HANG)
        if r.returncode == 0 and '3D view' in r.stdout: break
        if time.monotonic() > deadline: raise RuntimeError('no window')
        time.sleep(0.3)
    if width:
        rc('resize', f'w={width}', 'h=820')
    t = quiet('open')
    (out / 'initial.txt').write_text(t)
    names = rows(t)
    result['rows'] = names
    plan = None
    for k, name in enumerate(names):
        press_row(name, quiet(f'before {name}'))
        t = quiet(f'row {name}')
        (out / f'row-{k:02d}.txt').write_text(f'ROW {name}\n' + t)
        if edit == 'auto' and plan is None:
            for lab in AUTO:
                f = field_after(t, lab)
                if f:
                    try: v = float(f[1])
                    except ValueError: continue
                    nv = v - 10 if lab == 'Angle' else v + 1
                    plan = (name, lab, ('%g' % nv))
                    break
    if edit not in ('auto', 'none'):
        plan = tuple(edit.split('|'))
    result['edit'] = plan
    if plan and plan[0] == 'SK':
        # SK|sketch row|dimension button prefix|new value|relation button prefix (released)
        _, skrow, dim, val, rel = plan
        press_row(skrow, quiet('before sketch'))
        quiet('sketch row')
        rc('ui', 'act', 'q=role=button name="Edit Sketch"', 'press', 'wait=1')
        t = quiet('editing')
        (out / 'sk-0-editing.txt').write_text(t)
        def button_starting(t, prefix):
            for l in t.splitlines():
                m = re.match(r'\s*#([0-9a-f]+) button "(%s[^"]*)"' % re.escape(prefix), l)
                if m: return m[1], m[2]
            raise RuntimeError(f'no button {prefix}')
        b = button_starting(t, dim)
        rc('ui', 'act', f'node={b[0]}', 'press', 'wait=1')
        t = quiet('dimension picked')
        f = field_after(t, 'Value')
        if not f: raise RuntimeError('no Value field')
        rc('ui', 'type', f'node={f[0]}', f't={val}', 'from=0', f'to={len(f[1])}')
        rc('key', 'c=ReturnKey', 'wait=1')
        t = quiet('dimension typed')
        (out / 'sk-1-typed.txt').write_text(t)
        if rel != '-':
            try: b = button_starting(t, rel)
            except RuntimeError as e:
                result['notes'].append(str(e)); b = None
        if rel != '-' and b:
            rc('ui', 'act', f'node={b[0]}', 'press', 'wait=1')
            quiet('relation picked')
            rc('ui', 'act', 'q=role=button name="Release Reference"', 'press', 'wait=1')
            t = quiet('released')
            (out / 'sk-2-released.txt').write_text(t)
        rc('ui', 'act', 'q=role=button name="Finish Sketch"', 'press', 'wait=1')
        t = quiet('finished')
        (out / 'sk-3-finished.txt').write_text(t)
        for k, name in enumerate(rows(t)):
            press_row(name, quiet(f'before {name}'))
            t2 = quiet(f'edited row {name}')
            (out / f'erow-{k:02d}.txt').write_text(f'ROW {name}\n' + t2)
        before = doc.read_bytes()
        rc('ui', 'act', 'q=role=button name="Save"', 'press', 'wait=1')
        d2 = time.monotonic() + HANG
        while doc.read_bytes() == before and time.monotonic() < d2: time.sleep(0.3)
        time.sleep(0.5)
        shutil.copyfile(doc, out / 'saved.solid')
        result['saved_changed'] = doc.read_bytes() != before
        (out / 'final.txt').write_text(quiet('after save'))
        plan = None
    if plan:
        row, lab, val = plan
        press_row(row, quiet('before edit'))
        t = quiet('edit row')
        f = field_after(t, lab)
        if not f: raise RuntimeError(f'no field {lab} on {row}')
        rc('ui', 'type', f'node={f[0]}', f't={val}', 'from=0', f'to={len(f[1])}')
        rc('key', 'c=ReturnKey', 'wait=1')
        t = quiet('after edit')
        (out / 'edit.txt').write_text(t)
        # every row again after the edit
        for k, name in enumerate(rows(t)):
            press_row(name, quiet(f'before {name}'))
            t2 = quiet(f'edited row {name}')
            (out / f'erow-{k:02d}.txt').write_text(f'ROW {name}\n' + t2)
        before = doc.read_bytes()
        rc('ui', 'act', 'q=role=button name="Save"', 'press', 'wait=1')
        d2 = time.monotonic() + HANG
        while doc.read_bytes() == before and time.monotonic() < d2: time.sleep(0.3)
        time.sleep(0.5)
        shutil.copyfile(doc, out / 'saved.solid')
        result['saved_changed'] = doc.read_bytes() != before
        (out / 'final.txt').write_text(quiet('after save'))
    result['ok'] = True
except Exception as e:
    result['ok'] = False
    result['error'] = str(e)
    try: (out / 'error-tree.txt').write_text(ui())
    except Exception: pass
finally:
    if proc.poll() is None:
        try: rc('quit')
        except Exception as e: result['notes'].append(f'quit: {e}')
        try: proc.wait(timeout=HANG)
        except Exception: result['notes'].append('did not exit')
    result['exit'] = proc.poll()
    (out / 'result.json').write_text(json.dumps(result, indent=1))
    print(json.dumps({k: result.get(k) for k in ('doc', 'build', 'ok', 'error', 'edit', 'exit')}))
