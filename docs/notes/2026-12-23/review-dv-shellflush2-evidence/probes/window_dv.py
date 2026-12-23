"""Review DV: one hidden window. usage: window_dv.py <tree> <file> <label> <command...>
commands: ui (dump the tree), vol (wait for the exact volume line), save (Cmd+S), quit
Every wait is a bounded poll of something the window shows."""
import os, re, subprocess, sys, time
from pathlib import Path

R = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv')
tree, path, label = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
cmds = sys.argv[4:]
app = tree / 'target/release/solid'
remote = tree / 'target/release/solid-remote'
data, locks = R / 'win' / 'data', R / 'win' / 'locks'
data.mkdir(parents=True, exist_ok=True); locks.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', MAKEPAD_WINDOW='1320x820@1', SOLID_DATA_DIR=str(data), SOLID_LOCK_DIR=str(locks))
HANG = int((tree / 'tools/gate/hang-seconds').read_text().split()[0])
log = open(R / 'win' / (label + '.log'), 'w')
proc = subprocess.Popen([str(app), '--remote', path], env=env, stdout=log, stderr=log)
print(label, 'pid', proc.pid, flush=True)


def rc(*args):
    return subprocess.run([str(remote), str(proc.pid), *args], text=True, capture_output=True, timeout=HANG).stdout


def wait(read, accept, what, polls=None):
    polls = polls or HANG * 10
    value = None
    for _ in range(polls):
        value = read()
        if accept(value):
            return value
        time.sleep(0.1)
    raise AssertionError('waited for ' + what + ': ' + str(value)[-2000:])


def ui():
    return rc('ui')

try:
    wait(lambda: proc.poll() is None and ui(), lambda t: bool(t) and '3D view' in t, 'the window')
    for c in cmds:
        if c == 'ui':
            t = ui()
            (R / 'win' / (label + '.ui.txt')).write_text(t)
            print('ui saved', len(t), flush=True)
        elif c == 'vol':
            t = wait(ui, lambda t: 'mm, volume ' in t and 'checking exact geometry' not in t, 'exact volume')
            (R / 'win' / (label + '.vol.txt')).write_text(t)
            for m in re.finditer(r'[^\n]*(?:volume|area|mm2)[^\n]*', t):
                print('PROPS', m.group(0).strip(), flush=True)
        elif c.startswith('volx:'):
            want = 'volume ' + c[5:] + ' mm3'
            t = wait(ui, lambda t: want in t and 'checking exact geometry' not in t, want)
            for m in re.finditer(r'[^\n]*(?:volume|area|mm2)[^\n]*', t):
                print('PROPS', m.group(0).strip(), flush=True)
        elif c.startswith('press:'):
            name = c[6:]
            wait(ui, lambda t: f'button "{name}"' in t, 'button ' + name)
            r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
            print('press', name, 'handled' if 'handled:' in r else 'NOT HANDLED ' + r[-300:], flush=True)
        elif c.startswith('field:'):
            _, n, value = c.split(':', 2)
            node = rc('ui', 'find', 'role=text_field', f'nth={n}')
            m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
            whole = rc('ui', 'find', 'role=text_field', f'nth={n}', 'json=1')
            print('field before', node.strip()[:200], '| json', whole.strip()[:400], flush=True)
            mm = re.search(r'"(?:text|value)"\s*:\s*"([^"]*)"', whole)
            old = mm.group(1) if mm else (m.group(2) or '')
            rc('ui', 'type', 'node=' + m.group(1), f't={value}', 'from=0', f'to={len(old)}')
            after = rc('ui', 'find', 'role=text_field', f'nth={n}', 'json=1')
            print('field typed', after.strip()[:400], flush=True)
            rc('key', 'c=ReturnKey', 'wait=1')
        elif c.startswith('raw:'):
            print(rc(*c[4:].split('|')), flush=True)
        elif c == 'quit':
            pass
finally:
    print(rc('quit'), flush=True)
    try:
        proc.wait(timeout=HANG)
        print(label, 'exited', proc.returncode, flush=True)
    except subprocess.TimeoutExpired:
        print(label, 'STILL RUNNING after quit', flush=True)
