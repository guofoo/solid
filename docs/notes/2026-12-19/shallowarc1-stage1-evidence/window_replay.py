import json, os, re, subprocess as sp, time
from pathlib import Path

D = Path('/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1')
app = Path.cwd() / 'target/release/solid'
remote = app.with_name('solid-remote')
hang = int(Path('tools/gate/hang-seconds').read_text())
doc_path = D / 'replay_all.solid'
log_path = D / 'replay_window.log'
(D / 'data').mkdir(exist_ok=True)
(D / 'locks').mkdir(exist_ok=True)

env = dict(
    os.environ,
    MAKEPAD_HIDE_WINDOWS='1',
    MAKEPAD_WINDOW='1320x820@1',
    SOLID_DATA_DIR=str(D / 'data'),
    SOLID_LOCK_DIR=str(D / 'locks'),
    SOLID_ENGINE_TRACE='1',
)

with log_path.open('w') as log:
    p = sp.Popen([str(app), '--remote', str(doc_path)], env=env, stdout=log, stderr=log)
    pid = p.pid
    print(f'started pid={pid}', flush=True)

    def rc(*args):
        r = sp.run([str(remote), str(pid), *args], text=True, capture_output=True, timeout=hang)
        return r.stdout

    def watch(reason, fn):
        end = time.monotonic() + hang
        while p.poll() is None and time.monotonic() < end:
            v = fn()
            if v is not None:
                return v
            time.sleep(0.2)
        raise RuntimeError(f'timeout waiting for {reason}')

    try:
        watch('remote ready', lambda: True if f'pid={pid}' in log_path.read_text() else None)
        watch('Shell 1 row', lambda: True if 'button "Shell 1"' in rc('ui') else None)

        results = {}
        for name in ['Shell 1', 'Shell 2', 'Shell 3']:
            rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
            def settled():
                tree = rc('ui')
                if 'checking exact geometry' in tree or 'building' in tree or 'updating...' in tree:
                    return None
                if 'mm3' in tree or 'volume unavailable' in tree:
                    return tree
                return None
            tree = watch(f'settled {name}', settled)
            # Read full json values for measure, mass_note, body_mass, status, approx note
            tree_json = rc('ui', 'json=1')
            (D / f'window_{name.replace(" ", "_")}.ui').write_text(tree)
            (D / f'window_{name.replace(" ", "_")}.json').write_text(tree_json)
            # Extract all labels from json
            labels = []
            def walk(node):
                if isinstance(node, dict):
                    role = node.get('role', '')
                    path = node.get('path', '')
                    nid = node.get('id', '')
                    txt = node.get('text') or node.get('value') or node.get('name') or ''
                    if any(k in (str(path) + ' ' + str(nid)) for k in ['measure', 'mass', 'approx', 'status', 'note', 'volume']) or ('mm' in str(txt)):
                        labels.append((path, nid, role, txt))
                    for v in node.values():
                        walk(v)
                elif isinstance(node, list):
                    for item in node:
                        walk(item)
            try:
                walk(json.loads(tree_json))
            except Exception as e:
                labels.append(('parse_err', '', '', str(e)))
            results[name] = labels
            print(f'=== {name} ===', flush=True)
            for path, nid, role, txt in labels:
                if txt:
                    print(f'  [{path}|{nid}|{role}] {txt}', flush=True)
    finally:
        if p.poll() is None:
            q_out = rc('quit').strip()
            rc_code = p.wait(timeout=hang)
            print(f'quit pid={pid} reply={q_out!r} exit={rc_code}', flush=True)
        chk = sp.run(['pgrep', '-x', 'solid'], capture_output=True, text=True)
        gone = str(pid) not in chk.stdout.split()
        print(f'pgrep gone={gone} (remaining={chk.stdout.split()})', flush=True)
        assert gone, f'pid {pid} still running!'
