"""Review BK (slotcorners1) hidden-window driver. Values are read whole with json=1;
typed text is read back whole before Return. Hidden windows only, private folders,
ended with quit and checked gone with pgrep."""
import os, sys, json, re, time, shutil, contextlib, subprocess as sp
from pathlib import Path
HERE = Path(__file__).resolve().parent
BINS = {'trial': HERE/'bin-trial', 'before': HERE/'bin-before',
        'main': Path('/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-0ff26606')}
LIMIT = int(Path('/Users/edwardtan/git/solid-new/.worktrees/new/reviewP/tools/gate/hang-seconds').read_text())
OK = {'Sketch Top','Rectangle','Centre Rectangle','Slot','Circle','Point','Pick','Line','Path','Arc','Centreline',
      'Undo','Redo','Save','Offset','Sketch Mirror','Sketch Row','Sketch Ring','Apply Row','Apply Ring','Sketch Fillet',
      'Trim','Dimension','Fix','Delete','Horizontal','Vertical','Coincident','Parallel','Equal','Edit Sketch','Finish Sketch',
      'Extrude','Sketch on Face','Convert','Convert Entities','OK'}
class W: pass
def log(*a):
    with (HERE/'out'/'processes.txt').open('a') as f: print(time.strftime('%H:%M:%S'), *a, file=f)
def waitfor(what, f):
    end = time.monotonic()+LIMIT
    while time.monotonic() < end:
        v = f()
        if v: return v
    raise RuntimeError('waiting for '+what)
def remote(*a, check=True):
    r = sp.run([str(W.bin/'solid-remote'), str(W.app.pid), *a], capture_output=True, text=True)
    if check and r.returncode: raise RuntimeError((a, r.stdout, r.stderr))
    return r.stdout.strip()
def ui(): return remote('ui')
def node_json(n):
    return json.loads(remote('ui', 'node='+n, 'json=1'))['trees'][0]['nodes'][0]
def full(n): return node_json(n).get('value', '')
def status():
    # the bar read whole: find its node, then json=1
    line = remote('ui', 'find', 'path=status', 'state=visible')
    m = re.search(r'#([0-9a-f]+)', line)
    j = node_json(m[1])
    return j.get('value') or j.get('name') or j.get('label') or json.dumps(j)
def settle(): waitfor('settled', lambda: not re.search(r'updating[.]|checking exact|Solving', ui()))
def press(name):
    assert name in OK or re.match(r'^(Length |Radius |Diameter |Distance )', name), name
    if name == 'Save': assert W.file.name in remote('ui', 'find', 'role=window')
    r = remote('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    assert r.startswith('handled:'), (name, r)
def key(k='ReturnKey'): remote('key', 'c='+k, 'wait=1')
def pt(u, v, shift=False):
    x = round(650+3.29*u); y = round(450-3.29*v)
    for k in ('move', 'click'): remote('mouse', 'k='+k, 'x='+str(x), 'y='+str(y), 'shift='+str(int(shift)), 'wait=1')
def pick(*ps):
    press('Pick')
    for i, p in enumerate(ps): pt(*p, shift=i > 0)
    settle()
def draw(tool, *ps):
    press(tool)
    for p in ps:
        if p == 'arc': press('Arc')
        elif p == 'return': key()
        else: pt(*p)
    settle()
def fields():
    """[(node, label-ish line, whole value)] of every text field, values read with json=1."""
    out = []
    for line in ui().splitlines():
        m = re.search(r'#([0-9a-f]+) text_field', line)
        if m: out.append((m[1], line.strip(), full(m[1])))
    return out
def field(label):
    """The text field following a label in the tree (e.g. 'Corners')."""
    lines = ui().splitlines()
    for i, l in enumerate(lines):
        if re.search(r'"%s"' % re.escape(label), l) and 'text_field' not in l:
            for l2 in lines[i:i+6]:
                m = re.search(r'#([0-9a-f]+) text_field', l2)
                if m: return m[1]
    raise RuntimeError('no field '+label)
def put(n, value, enter=True):
    old = full(n)
    r = remote('ui', 'type', 'node='+n, 't='+str(value), 'from=0', 'to='+str(len(old)))
    assert r.startswith('handled:'), r
    got = full(n)
    assert got == str(value), ('readback', got, value)
    with (W.dir/'typed.txt').open('a') as f: print(n, repr(old), '->', repr(got), file=f)
    if enter: key(); settle()
def size(value): put(field_size(), value, enter=False)
def field_size():
    for n, line, v in fields():
        return n
def save(label):
    press('Save')
    waitfor('saved', lambda: W.file.exists() and W.file.name+' - Solid' in remote('ui','find','role=window')
            and '*' not in remote('ui','find','role=window') and 'Saving' not in status())
    p = W.dir/(label+'.solid'); shutil.copyfile(W.file, p)
    return json.loads(p.read_text())
def sk(doc): return [it for it in doc['items'] if 'sketch' in it][-1]['sketch']
@contextlib.contextmanager
def window(name, which='trial', start=None):
    W.bin = BINS[which]
    W.dir = HERE/'parts'/which/name
    if W.dir.exists(): shutil.rmtree(W.dir)
    W.dir.mkdir(parents=True)
    W.file = W.dir/'working.solid'
    if start: shutil.copyfile(start, W.file)
    out = W.dir/'app.log'
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=str(HERE/'data'), SOLID_LOCK_DIR=str(HERE/'locks'))
    with out.open('w') as f:
        W.app = sp.Popen([str(W.bin/'solid'), '--remote', str(W.file)], env=env, stdout=f, stderr=sp.STDOUT)
    log('started', W.app.pid, which, name)
    try:
        def ready():
            if W.app.poll() is not None: raise RuntimeError(out.read_text()[-600:])
            return '[makepad-remote] pid='+str(W.app.pid) in out.read_text()
        waitfor('announcement', ready)
        waitfor('window', lambda: ' window "' in remote('ui','find','role=window',check=False))
        if not start: press('Sketch Top')
        yield
    finally:
        if W.app.poll() is None:
            log('quit', W.app.pid, remote('quit', check=False))
            waitfor('exit', lambda: W.app.poll() is not None)
        c = sp.run(['/usr/bin/pgrep','-x','solid'], text=True, capture_output=True)
        assert str(W.app.pid) not in c.stdout.split()
        log('gone', W.app.pid, W.app.returncode)
