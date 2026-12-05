# Review X step 3, by the window: every row of every gate part selected alone, Circular Pattern
# pressed. Does any build at once about a world axis nobody gave? (wait / built-picked / refused)
import sys; sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/probes')
from special import *
REPO = Path('/Users/edwardtan/git/solid-new/.worktrees/reviewA')
def answer(w):
    w.until('an answer', lambda: (w.status() or '') and 'Building' not in w.status() and 'checking' not in w.ui()); return w.status()
files = sys.argv[1:] or sorted(str(p.relative_to(REPO)) for p in (REPO/'tools/gate/parts').glob('*.solid'))
for f in files:
    d = json.loads((REPO/f).read_text()); names = [i['name'] for i in d['items']]
    tag = 'rows-' + Path(f).stem; p = WORK/(tag+'.solid'); shutil.copy(REPO/f, p)
    try:
        with opened(p, tag) as w:
            w.until('rows', lambda: all(n in w.ui() for n in names[:1]))
            for n in names:
                if f'button "{n}' not in w.ui(): print(f'ROW {f} {n}: not in the tree'); continue
                w.pressp(n); w.settled()
                before = [b for b in w.buttons() if b.startswith('Circular Pattern ')]
                w.press('Circular Pattern'); s = answer(w)
                after = [b for b in w.buttons() if b.startswith('Circular Pattern ')]
                waiting = 'Cancel Circular Pattern' in w.ui()
                kind = 'WAITS' if waiting else ('BUILT' if len(after) > len(before) else 'REFUSED')
                axis = ''
                if kind == 'BUILT':
                    fl = fields(w.ui()); axis = fl[1][1] if len(fl) > 1 else '?'
                print(f'ROW {f} {n}: {kind} axis={axis!r} said={s[:140]!r}', flush=True)
                if waiting: w.key('Escape')
                elif kind == 'BUILT': w.press('Undo'); w.settled()
    except Exception as e: print('ROW', f, 'ERROR', repr(e)[:300], flush=True)
