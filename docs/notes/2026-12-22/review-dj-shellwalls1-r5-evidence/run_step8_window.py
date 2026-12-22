import json, os, re, shutil, subprocess, time

WIN = '/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/win'
SRC = '/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/crates/model/tests/shell_documents/review_de/pat_roundtrip_45848969577.solid.unchecked'
SOLID = './target/release/solid'
REMOTE = './target/release/solid-remote'

def remote(pid, *args):
    r = subprocess.run([REMOTE, str(pid), *args], text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return r.stdout

def get_ui(pid):
    out = remote(pid, 'ui', 'json=1')
    for ln in out.splitlines():
        if ln.startswith('{'):
            return json.loads(ln)['trees'][0]['nodes']
    return []

def dump_panel(nodes):
    info = {}
    for n in nodes:
        p = n.get('path', '')
        b = n.get('bounds', [0, 0, 0, 0])
        if b[2] <= 0 or b[3] <= 0:
            continue
        if 'status_line.status' in p:
            info['status'] = n.get('text') or n.get('name')
        elif 'property_scroll' in p:
            txt = n.get('value') or n.get('text') or n.get('name') or ''
            if txt:
                info.setdefault('props', []).append((p.split('property_scroll.', 1)[-1], n.get('role'), txt))
        elif 'object_list' in p and p.endswith('.name'):
            info.setdefault('tree', []).append((n.get('name'), b))
    return info

os.makedirs(WIN, exist_ok=True)
data_dir = f'{WIN}/data'
lock_dir = f'{WIN}/locks'
shutil.rmtree(data_dir, ignore_errors=True)
shutil.rmtree(lock_dir, ignore_errors=True)
os.makedirs(data_dir)
os.makedirs(lock_dir)

doc_copy = f'{WIN}/far_outback.solid.unchecked'
shutil.copy2(SRC, doc_copy)
log_path = f'{WIN}/app.log'
env = os.environ.copy()
env['MAKEPAD_HIDE_WINDOWS'] = '1'
env['SOLID_DATA_DIR'] = data_dir
env['SOLID_LOCK_DIR'] = lock_dir

print('START:', time.strftime('%a %b %d %H:%M:%S %Z %Y'))
log_f = open(log_path, 'w')
proc = subprocess.Popen([SOLID, '--remote', doc_copy], env=env, stdout=log_f, stderr=subprocess.STDOUT)
pid = None
try:
    for _ in range(150):
        time.sleep(0.2)
        txt = open(log_path).read()
        m = re.search(r'\[makepad-remote\] pid=(\d+)', txt)
        if m:
            pid = int(m.group(1))
            break
    assert pid is not None, f'No remote pid in {log_path}'
    print(f'HIDDEN WINDOW PID={pid}')

    # Wait for root item in object list
    root = None
    for _ in range(100):
        nodes = get_ui(pid)
        panel = dump_panel(nodes)
        if panel.get('tree'):
            root = panel['tree'][0]
            break
        time.sleep(0.2)
    assert root is not None, 'No tree items found'
    print('TREE:', [t[0] for t in panel['tree']])
    b = root[1]
    remote(pid, 'click', f'x={b[0]+b[2]/2:.1f}', f'y={b[1]+b[3]/2:.1f}', 'wait=1')

    # Wait for exact final measurement (no Building/Updating, and wait up to 60s for exact refinement to finish)
    last_props = None
    stable = 0
    for _ in range(240):
        nodes = get_ui(pid)
        panel = dump_panel(nodes)
        props = [(k, txt) for k, _, txt in panel.get('props', [])]
        joined = ' '.join(t for _, t in props)
        if ('mm3' in joined or 'mm2' in joined) and 'Building' not in joined and 'Updating' not in joined and 'Refining' not in joined:
            if props == last_props:
                stable += 1
            else:
                stable = 0
                last_props = props
            # Once non-about exact arrives and is stable, or after 25 polls (~5s) stable
            if ('about' not in joined and stable >= 5) or stable >= 30:
                break
        time.sleep(0.25)

    print('STATUS:', panel.get('status'))
    for k, role, txt in panel.get('props', []):
        print(f'  PROP [{k}] ({role}): {txt!r}')
    remote(pid, 'grab', f'out={WIN}/far_outback.png')
finally:
    if pid is not None:
        q = remote(pid, 'quit')
        print('QUIT RESPONSE:', q.strip())
    rc = proc.wait(timeout=30)
    log_f.close()
    print('EXITED:', rc, time.strftime('%a %b %d %H:%M:%S %Z %Y'))
