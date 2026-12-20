import os, re, subprocess, sys, time
from pathlib import Path

BASE = Path('/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cr')
DATA_DIR = BASE / 'win_data'
LOCK_DIR = BASE / 'win_locks'
DATA_DIR.mkdir(parents=True, exist_ok=True)
LOCK_DIR.mkdir(parents=True, exist_ok=True)

CASES = [
    ('case1_120km', BASE / 'docs/case1_120km.solid.unchecked'),
    ('case2_chamfer4', BASE / 'docs/case2_chamfer4.solid.unchecked'),
    ('case3_slab1km_z', BASE / 'docs/case3_slab1km_z.solid.unchecked'),
    ('case3_slab1km_y', BASE / 'docs/case3_slab1km_y.solid.unchecked'),
]

BUILDS = [
    ('main', Path('/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm')),
    ('trial', Path('/Users/edwardtan/git/solid-new/.worktrees/new/reviewR')),
]

def rc(remote, pid, *args):
    p = subprocess.run([str(remote), str(pid), *args], capture_output=True, text=True)
    return p.stdout

def extract_props(tree):
    lines = []
    for line in tree.splitlines():
        s = line.strip()
        if any(k in s for k in ['mm3', 'mm2', 'Mass ', 'approximate', 'checking exact', 'building', 'updating', 'unavailable', 'The shell', 'failed']):
            lines.append(s)
    return lines

def run_one(build_name, root, case_name, doc_path):
    app = root / 'target/release/solid'
    remote = root / 'target/release/solid-remote'
    log_path = BASE / f'win_{build_name}_{case_name}.log'
    env = dict(os.environ)
    env['MAKEPAD_HIDE_WINDOWS'] = '1'
    env['SOLID_DATA_DIR'] = str(DATA_DIR / f'{build_name}_{case_name}')
    env['SOLID_LOCK_DIR'] = str(LOCK_DIR / f'{build_name}_{case_name}')
    Path(env['SOLID_DATA_DIR']).mkdir(parents=True, exist_ok=True)
    Path(env['SOLID_LOCK_DIR']).mkdir(parents=True, exist_ok=True)

    with log_path.open('w') as log:
        proc = subprocess.Popen([str(app), '--remote', str(doc_path)], env=env, stdout=log, stderr=log)
        pid = proc.pid
        first_answer = None
        final_answer = None
        full_json = ''
        try:
            # Wait for UI ready (up to 400 tries * 0.08s = 32s)
            ready = False
            for _ in range(400):
                tree = rc(remote, pid, 'ui')
                if 'button "Select"' in tree and 'button "Shell 1"' in tree:
                    ready = True
                    break
                time.sleep(0.08)
            if not ready:
                print(f"[{build_name}/{case_name}] UI not ready!")
                return
            # Click Shell 1 to show Properties
            rc(remote, pid, 'ui', 'act', 'q=role=button name="Shell 1"', 'press', 'wait=1')
            # Poll Properties: record first answer with mm3/mm2/failed, then watch until at rest
            last_props = None
            stable = 0
            for _ in range(500):
                tree = rc(remote, pid, 'ui')
                props = extract_props(tree)
                has_reading = any(('mm3' in l or 'mm2' in l or 'unavailable' in l or 'The shell' in l) for l in props)
                still_busy = any(('building' in l or 'updating' in l or 'checking exact' in l) for l in props)
                if has_reading and first_answer is None:
                    first_answer = list(props)
                if has_reading and not still_busy:
                    if props == last_props:
                        stable += 1
                        if stable >= 6:
                            final_answer = list(props)
                            break
                    else:
                        last_props = props
                        stable = 0
                time.sleep(0.08)
            if final_answer is None:
                final_answer = extract_props(rc(remote, pid, 'ui'))
            # Also read full JSON of labels in Properties so no truncation at 40 chars!
            full_json = rc(remote, pid, 'ui', 'find', 'role=label', 'json=1')
            (BASE / f'win_{build_name}_{case_name}_labels.json').write_text(full_json)
        finally:
            rc(remote, pid, 'quit')
            for _ in range(200):
                if proc.poll() is not None:
                    break
                time.sleep(0.05)
            # Confirm via pgrep
            chk = subprocess.run(['/usr/bin/pgrep', '-f', str(doc_path)], capture_output=True, text=True)
            gone = (chk.returncode != 0)
            print(f"=== {build_name} / {case_name} (pid={pid}, exit={proc.poll()}, pgrep_gone={gone}) ===")
            print("  FIRST:", first_answer)
            print("  FINAL:", final_answer)
            # Extract full non-truncated label strings from JSON
            import json
            try:
                j = json.loads(full_json)
                nodes = j.get('nodes', j) if isinstance(j, dict) else j
                texts = []
                if isinstance(nodes, list):
                    for n in nodes:
                        t = n.get('text') or n.get('name') or ''
                        if any(k in t for k in ['mm3', 'mm2', 'Mass ', 'approximate', 'checking', 'unavailable', 'The shell', ' x ']):
                            texts.append(t)
                print("  FINAL_FULL_LABELS:", texts)
            except Exception as e:
                print("  JSON_PARSE_NOTE:", e, full_json[:300])

for bname, broot in BUILDS:
    for cname, cpath in CASES:
        run_one(bname, broot, cname, cpath)
PY
