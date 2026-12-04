# Review J pass 2, finding 8 on the hidden window: the cylinder's height changed, then Other end
# pressed on the Hole at once; after the build lands, From end must read 60 - 15 = 45 (upper end).
import json, os, re, shutil, subprocess, sys, time
app, remote, src, work, data, locks, runs = sys.argv[1:8]
HANG = 900
def wait(f, what):
    end = time.monotonic() + HANG
    while time.monotonic() < end:
        v = f()
        if v: return v
        time.sleep(0.05)
    raise SystemExit(f'gave up: {what}')
results = []
for run in range(int(runs)):
    path = os.path.join(work, f'other-end-{run}.solid')
    shutil.copy(src, path)
    log = open(os.path.join(work, f'other-end-{run}.log'), 'w')
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1', SOLID_DATA_DIR=data, SOLID_LOCK_DIR=locks)
    p = subprocess.Popen([app, '--remote', path], env=env, stdout=log, stderr=log)
    pid = str(p.pid)
    rc = lambda *a: subprocess.run([remote, pid, *a], capture_output=True, text=True, timeout=HANG).stdout
    ui = lambda: rc('ui')
    wait(lambda: '3D view' in ui() and 'checking exact' not in ui(), 'open')
    def press(name):
        r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
        assert 'handled' in r, (name, r)
    def field(label):
        t = ui()
        m = re.search(r'static_text "' + re.escape(label) + r'".*?\n\s*#([0-9a-f]+) text_field(?: ="([^"]*)")?', t)
        return (m.group(1), m.group(2) or '') if m else None
    press('Cylinder 1')
    node, old = wait(lambda: field('Height'), 'Height field')
    rc('ui', 'type', f'node={node}', 't=60', 'from=0', f'to={len(old)}')
    rc('key', 'c=ReturnKey', 'wait=1')
    press('Hole 1')
    wait(lambda: 'Other end' in ui(), 'Other end button')
    checking_at_press = 'checking exact' in ui()
    press('Other end')
    wait(lambda: 'checking exact' not in ui() and field('From end') and field('From end')[1] not in ('',), 'settle')
    time_ok = wait(lambda: field('From end'), 'From end')
    status = [l for l in ui().splitlines() if '#17b' in l]
    press('Save')
    wait(lambda: '*' not in (re.search(r'window "([^"]*)"', ui()) or [None, '*'])[1], 'saved')
    rc('quit')
    p.wait(timeout=HANG)
    doc = json.load(open(path))
    cyl = None
    def walk(o):
        global cyl
        if isinstance(o, dict):
            if 'cylinder' in o and isinstance(o['cylinder'], dict) and 'from_end' in o['cylinder']: cyl = o['cylinder']
            for v in o.values(): walk(v)
        elif isinstance(o, list):
            for x in o: walk(x)
    walk(doc)
    results.append((run, checking_at_press, time_ok[1], cyl, status[0].strip()[:120] if status else ''))
    print(json.dumps(results[-1]), flush=True)
ok = sum(1 for r in results if r[3] and abs(r[3]['from_end'] - 45) < 1e-6 and r[3]['upper'])
print(f'OTHER END: {ok} of {len(results)} runs saved From end 45 from the upper end; pressed while checking in {sum(1 for r in results if r[1])}')
