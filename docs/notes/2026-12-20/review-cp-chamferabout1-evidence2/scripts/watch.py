# Review CP: open a document hidden, record what the window shows as it changes, until it is at rest
# (the visible texts unchanged for `rest` seconds after settled, and no "being built"), bounded.
import sys, time, json
from cp import *

def snapshot(w):
    t = w.tree()
    rows = [m[0] for m in re.findall(r'button "([^"]*)" focusable (\d+),(\d+) \d+x23', t) if int(m[1]) < 230 and 171 < int(m[2]) < 745]
    notes = re.findall(r'static_text "([^"]*)" 69,', t)
    props = [x for x in re.findall(r'static_text "([^"]*)" 108[0-9],', t)]
    return t, dict(bar=w.bar(), rows=rows, notes=notes, props=[p for p in props if any(k in p for k in ('volume', 'area', 'chamfer', 'fillet', 'about', 'exact', 'edge', 'Chamfer', 'Fillet', 'triangle', 'shell', 'Shell', 'body'))])

def watch(w, limit=300, rest=20, select=None):
    seen = []
    start = time.monotonic()
    end = start + limit
    stable_since = None
    last = None
    selected = False
    while time.monotonic() < end:
        if select and not selected:
            try:
                w.press(select); selected = True
            except Exception:
                try:
                    w.press(select, prefix=True); selected = True
                except Exception:
                    pass
        t, s = snapshot(w)
        if s != last:
            seen.append((round(time.monotonic() - start, 2), s))
            last = s
            stable_since = time.monotonic()
        busy = 'being built' in t or 'checking exact' in t
        if not busy and time.monotonic() - stable_since > rest and '"settled":true' in w.rc('settled'):
            return seen, True, t
    return seen, False, t

if __name__ == '__main__':
    src, tag = sys.argv[1], sys.argv[2]
    select = sys.argv[3] if len(sys.argv) > 3 else None
    save = len(sys.argv) > 4 and sys.argv[4] == 'save'
    limit = int(os.environ.get('LIMIT', '300'))
    with session(tag, src) as w:
        seen, rest, t = watch(w, limit=limit, select=select)
        (w.root / 'tree.txt').write_text(t)
        (w.root / 'seen.json').write_text(json.dumps(seen, indent=1))
        for when, s in seen:
            print(when, json.dumps(s))
        print('AT_REST' if rest else 'NOT_AT_REST_AFTER_%d' % limit)
        if save:
            b = w.save('saved')
            print('SAVED', len(b), 'bytes')
