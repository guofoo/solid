from special import *
SRC = Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-l-probes/win/face-line.solid')
def pn(d): return [i.get('pick_names') for i in d['items'] if i['name'] == 'Sketch 1']
def go():
    t = 'up3'; p = copyof(t, SRC)
    with opened(p, t) as w:
        w.settled(); w.press('Top'); w.press('Sketch 1'); d0 = w.save(); print('UP2 saved before:', pn(d0), flush=True)
        x, y = w.centre(); w.press('Use Pick'); print('UP2 Use Pick:', w.status(), flush=True)
        hit = None
        for dx, dy in [(a, b) for a in range(-300, 301, 30) for b in (-60, 0, 60)]:
            w.rc('mouse', 'k=move', f'x={x+dx}', f'y={y+dy}', 'wait=1'); st = w.status() or ''
            if 'Box 2' in st or 'Box 1' not in st and 'top of' in st: hit = (x+dx, y+dy, st); break
        print('UP2 hover:', hit, flush=True)
        w.click(*(hit[:2] if hit else (x+40, y))); w.settled(); print('UP2 face clicked:', state(w, t+'1'), [b for b in w.buttons() if 'Pick' in b], flush=True)
        d1 = w.save(); print('UP2 saved after click:', pn(d1), flush=True)
        w.press('Undo'); w.settled(); print('UP2 Undo:', state(w, t+'2'), pn(w.save()), flush=True)
        w.press('Redo'); w.settled(); print('UP2 Redo:', state(w, t+'3'), pn(w.save()), flush=True)
    with opened(p, t+'-reopen') as w:
        w.settled(); print('UP2 reopened:', w.status(), pn(json.loads(p.read_text())), flush=True)
wrap(go)
