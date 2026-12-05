from special import *
SRC = Path('/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/fixtures/review-missing-line.solid')
def texts(w): return [m for m in re.findall(r'static_text "([^"]*)"', w.ui()) if any(k in m for k in ('Use Pick','pick','Pick','click','gone','replacement'))]
def go(order):
    t = 'f2-'+order; p = copyof(t, SRC)
    with opened(p, t) as w:
        w.settled(); rows = re.findall(r'button "([^"]*\(failed\)[^"]*)"', w.ui()); print('F2', t, 'failed rows:', rows, flush=True)
        w.press('Top'); w.press('Fit'); row(w, rows[0]); w.settled()
        print('   row pressed:', state(w, t+'0'), '\n   panel words:', texts(w), '| buttons:', [b for b in w.buttons() if 'Pick' in b or 'Replace' in b], flush=True)
        x, y = w.centre()
        if order == 'old':
            w.click(x, y); w.settled(); print('   face clicked first:', state(w, t+'1'), '| buttons:', [b for b in w.buttons() if 'Pick' in b], flush=True)
        else:
            w.press('Use Pick'); print('   Use Pick ->', w.status(), flush=True)
            found = None
            for dx in range(0, 300, 3):
                w.rc('mouse', 'k=move', f'x={x+dx}', f'y={y}', 'wait=1'); st = w.status() or ''
                if 'edge' in st.lower(): found = (x+dx, y, st); break
            print('   hover:', found, flush=True)
            if found: w.click(found[0], found[1]); w.settled(); print('   edge clicked:', state(w, t+'1'), '| buttons:', [b for b in w.buttons() if 'Pick' in b], flush=True)
            d = w.save(); print('   saved Fillet 1:', [(i['name'], i.get('fillet'), [pn.get('description') for pn in i.get('pick_names') or []]) for i in d['items'] if i['name'].startswith('Fillet')], flush=True)
for o in ('old', 'new'): wrap(go, o)
