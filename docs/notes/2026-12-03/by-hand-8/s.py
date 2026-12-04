#!/usr/bin/env python3 -I
# Drives one running Solid window by its pid (env P). Usage: s.py CMD ARGS...
# Several commands can be chained with ' ; ' as separate argv item ';'.
import os, re, subprocess, sys, time
W = '/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester8'
R = '/Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote'
P = os.environ['P']

def rc(*a):
    r = subprocess.run([R, P, *a], text=True, capture_output=True, timeout=60)
    return r.stdout + r.stderr

def ui():
    return rc('ui')

def texts():
    out = []
    for line in ui().splitlines():
        m = re.search(r'(static_text|button|text_field|check_box|menu_item|list_item)\s*(?:on |off )?(?:="([^"]*)"|"([^"]*)")?(.*?)(\d+),(\d+) (\d+)x(\d+)', line)
        if not m: continue
        role = m.group(1); name = m.group(2) if m.group(2) is not None else m.group(3)
        x, y = int(m.group(5)), int(m.group(6))
        if role == 'button' and y < 120: continue  # toolbars
        if 'offscreen' in line: continue
        out.append(line.strip())
    return '\n'.join(out)

def wait(text, gone=False, secs=40):
    end = time.time() + secs
    while time.time() < end:
        t = ui()
        if (text in t) != gone:
            return True
        time.sleep(.2)
    print(f'TIMEOUT waiting for {"absence of " if gone else ""}{text!r}')
    return False

def canvas():
    node = rc('ui', 'find', 'role=canvas')
    return tuple(map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups()))

def to_px(u, v):
    if 'SC' in os.environ:
        sc = float(os.environ['SC']); ox = float(os.environ['OX']); oy = float(os.environ['OY'])
        return (f'x={round(ox + float(u)*sc)}', f'y={round(oy - float(v)*sc)}')
    x, y, w, h = canvas()
    s = min(w, h) / 200
    return (f'x={round(x + w/2 + float(u)*s)}', f'y={round(y + h/2 - float(v)*s)}')

def run(cmd, a):
    if cmd == 't':
        print(texts())
    elif cmd == 'st':  # status line and panel only
        for line in ui().splitlines():
            if 'static_text' in line and 'offscreen' not in line:
                m = re.search(r' (\d+),(\d+) ', line)
                if m and (int(m.group(1)) > 1070 or int(m.group(2)) > 780):
                    print(line.strip())
    elif cmd == 'tree':
        for line in ui().splitlines():
            m = re.search(r'button "([^"]*)" focusable (\d+),(\d+)', line)
            if m and int(m.group(3)) > 170 and int(m.group(2)) < 230:
                print(line.strip())
    elif cmd == 'raw':
        print(ui())
    elif cmd == 'p':
        role = a[1] if len(a) > 1 else 'button'
        r = rc('ui', 'act', f'q=role={role} name="{a[0]}"', 'press', 'wait=1')
        if 'handled:' not in r: print('PRESS FAILED', a[0], r.strip()[:300])
    elif cmd == 'tog':
        r = rc('ui', 'act', f'q=role=check_box name="{a[0]}"', 'toggle', 'wait=1')
        if 'handled:' not in r: print('TOGGLE FAILED', a[0], r.strip()[:300])
    elif cmd == 'm':
        r = rc('ui', 'act', f'q=role=menu_item name="{a[0]}"', 'press', 'wait=1')
        if 'handled:' not in r: print('MENU FAILED', a[0], r.strip()[:300])
    elif cmd == 'f':
        node = rc('ui', 'find', 'role=text_field', f'nth={a[0]}')
        m = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', node)
        if not m: print('NO FIELD', a[0], node); return
        r = rc('ui', 'type', f'node={m[1]}', f't={a[1]}', 'from=0', f'to={len(m[2] or "")}')
        if 'handled:' not in r: print('TYPE FAILED', r[:300])
        if len(a) > 2 and a[2] == 'e':
            rc('key', 'c=ReturnKey', 'wait=1')
    elif cmd == 'fields':
        print(rc('ui', 'find', 'role=text_field'))
    elif cmd == 'pt':  # sketch coordinates in the 200 mm field
        at = to_px(a[0], a[1])
        extra = a[2:]
        rc('mouse', 'k=move', *at, *extra, 'wait=1')
        rc('mouse', 'k=click', *at, *extra, 'wait=1')
    elif cmd == 'mv':
        rc('mouse', 'k=move', *to_px(a[0], a[1]), 'wait=1')
    elif cmd == 'c':  # window click
        rc('mouse', 'k=move', f'x={a[0]}', f'y={a[1]}', 'wait=1')
        rc('mouse', 'k=click', f'x={a[0]}', f'y={a[1]}', *a[2:], 'wait=1')
    elif cmd == 'hover':
        rc('mouse', 'k=move', f'x={a[0]}', f'y={a[1]}', 'wait=1')
    elif cmd == 'k':
        print(rc('key', f'c={a[0]}', *a[1:], 'wait=1').strip()[:200])
    elif cmd == 'g':
        rc('mouse', 'k=move', 'x=1300', 'y=770', 'wait=1')
        print(rc('grab', f'out={W}/pics/{a[0]}.png').strip()[:120])
    elif cmd == 'w':
        wait(a[0])
    elif cmd == 'wg':
        wait(a[0], gone=True)
    elif cmd == 'v':  # wait for an exact settled volume and print the panel's volume line
        end = time.time() + 60
        while time.time() < end:
            t = ui()
            if 'checking exact' not in t and '(checking)' not in t and 'building' not in t.lower():
                break
            time.sleep(.3)
        for line in t.splitlines():
            if 'mm3' in line or 'volume' in line.lower():
                print(line.strip())
    elif cmd == 'sleep':
        time.sleep(float(a[0]))
    elif cmd == 'x':
        print(rc(*a))
    else:
        print('unknown', cmd)

args = sys.argv[1:]
cur = []
for tok in args + [';']:
    if tok == ';':
        if cur:
            run(cur[0], cur[1:])
        cur = []
    else:
        cur.append(tok)
