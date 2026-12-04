# Review J pass 2: type a second dimension while the first one solves on the worker; does what was typed survive?
import re, subprocess, sys, time, json
remote, pid, out = sys.argv[1], sys.argv[2], sys.argv[3]
def rc(*a):
    return subprocess.run([remote, pid, *a], capture_output=True, text=True, timeout=900).stdout
def ui(): return rc('ui')
def wait(pred, what, limit=900):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        t = ui()
        if pred(t): return t
        time.sleep(0.05)
    raise SystemExit(f'gave up waiting for {what}')
def press(name):
    r = rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1')
    assert 'handled' in r, (name, r)
def value_field(t):
    m = re.search(r'static_text "Value".*?\n\s*#([0-9a-f]+) text_field(?: ="([^"]*)")?', t)
    return (m.group(1), m.group(2) or '') if m else (None, None)
first, first_new, second, second_new = sys.argv[4], sys.argv[5], sys.argv[6], sys.argv[7]
press(first)
t = wait(lambda t: value_field(t)[0], 'the first Value field')
node, old = value_field(t)
rc('ui', 'type', f'node={node}', f't={first_new}', 'from=0', f'to={len(old)}')
rc('key', 'c=ReturnKey', 'wait=1')
t0 = ui()
busy_at_return = 'solving' in t0.lower() or 'Solving' in t0
# The second dimension, typed but not committed.
press(second)
t = wait(lambda t: value_field(t)[0], 'the second Value field')
node2, old2 = value_field(t)
rc('ui', 'type', f'node={node2}', f't={second_new}', 'from=0', f'to={len(old2)}')
typed_while = [l for l in ui().splitlines() if '#17b' in l]
# Wait until the first edit has landed: its button shows the new value.
key = first.split(' = ')[0]
t = wait(lambda t: f'button "{key} = {first_new}' in t, 'the first edit to land')
after = value_field(t)
rc('key', 'c=ReturnKey', 'wait=1')
key2 = second.split(' = ')[0]
t = wait(lambda t: f'button "{key2} = ' in t and 'olving' not in t, 'the second edit', 300)
labels = [l.strip() for l in t.splitlines() if f'button "{key2} = ' in l or f'button "{key} = ' in l]
print(json.dumps({'status_while_typing': typed_while, 'field_after_first_landed': after, 'labels_after_return': labels}))
