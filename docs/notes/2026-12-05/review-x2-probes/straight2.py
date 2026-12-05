# Review X2: a straight edge as the axis. Box 1 (10 x 10 x 10, x 20..30, y 0..10, z 10..20) as a
# whole body, turned about one of its own vertical edges: 6 copies -> by hand 4392.305 (the union of
# six squares about a corner: 6 x 50 (tan30 - tan15 + 1 - tan15 + 1 - cot60) x 10); Count 4 -> 4000.
# mode after: Box 1 selected, Circular Pattern, the edge clicked. mode before: the edge picked with it.
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
import hashlib
mode = sys.argv[1]
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:12]
def answer(w):
    w.until('an answer', lambda: (w.status() or '') and 'Building' not in w.status() and 'checking' not in w.ui()); return w.status()
items = [box(1, 'Box 1', 10., 10., 10., (25., 5., 15.)), box(2, 'Box 2', 10., 10., 10., (-40., 5., 0.))]
for it in items[1:]: it['name'] = 'Box 2'
p = fixture(f'st2-{mode}', items)
with opened(p, f'st2-{mode}') as w:
    w.expect('button "Box 1"'); w.press('Iso'); w.press('Fit'); w.settled()
    x, y, ww, hh = w.canvas(); found = {}
    for yy in range(y+60, y+hh-60, 10):
        for xx in range(x+60, x+ww-60, 14):
            w.click(xx, yy); s = w.status() or ''
            if ' edge (' in s:
                pair = set(s.split('(')[1].rstrip(')').split(' / '))
                who = 'Box 1' if 'Box 1' in s else 'Box 2'
                if pair & {'front', 'back'} and pair & {'left', 'right'} and (who, 'v') not in found: found[(who, 'v')] = (xx, yy, s)
                if pair & {'top', 'bottom'} and (who, 'h') not in found: found[(who, 'h')] = (xx, yy, s)
            w.key('Escape')
            if len(found) >= 3 and ('Box 1', 'v') in found and ('Box 2', 'v') in found: break
        if ('Box 1', 'v') in found and ('Box 2', 'v') in found: break
    print('   edges found', found)
    ex, ey, ename = found[('Box 1', 'v')]
    w.pressp('Box 1')
    if mode == 'before': w.click(ex, ey, shift=True); print('   picked:', w.status())
    w.press('Circular Pattern'); print('   pressed:', answer(w))
    if mode == 'after':
        if ('Box 2', 'v') in found:
            w.click(*found[('Box 2', 'v')][:2]); print('   other part edge:', answer(w), '| waits', 'Cancel Circular Pattern' in w.ui())
        w.click(ex, ey); print('   clicked edge:', answer(w))
    rows = [b for b in w.buttons() if b.startswith('Circular Pattern ')]
    if rows:
        v6 = w.exact(); fl = fields(w.ui())
        print(f'STRAIGHT {mode}: rows={rows} volume6={v6} (hand 4392.305) axis_field={fl[1][1] if len(fl)>1 else None!r} fields={fl[:5]}')
        doc = w.save(); pat = doc['items'][-1]; print('   saved', pat.get('pattern'), pat.get('pick_names'))
        b1 = sha(p)
        cnt = [i for i, (n, v) in enumerate(fl) if v == '6']
        if cnt:
            field(w, cnt[0], '4'); answer(w); print(f'STRAIGHT {mode}: count 4 volume={w.exact()} (hand 4000) status={w.status()!r}')
            w.press('Undo'); answer(w); print('   undo count:', w.status(), w.exact())
        w.press('Undo'); answer(w); print('   undo pattern:', w.status(), [b for b in w.buttons() if b.startswith('Circular Pattern ')])
        w.press('Redo'); answer(w); print('   redo pattern:', w.status(), [b for b in w.buttons() if b.startswith('Circular Pattern ')], w.exact())
        shutil.copy(p, OUT/f'st2-{mode}-built.solid')
    else:
        print(f'STRAIGHT {mode}: nothing built; waits', 'Cancel Circular Pattern' in w.ui())
