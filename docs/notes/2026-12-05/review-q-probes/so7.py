from so5 import *
def edge_hunt(tool):
    t = f'so7-{tool}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); n0 = names_saved(w)
        w.press('Iso'); w.press('Fit'); TOOLS5[tool](w); x, y = w.b2
        x, y = w.centre(); found = None
        for dx in range(0, 400, 3):
            X = x + dx; w.rc('mouse', 'k=move', f'x={X}', f'y={y}', 'wait=1'); st = w.status() or ''
            if 'edge' in st.lower() and 'Box 2' in st: found = (X, y, st); break
        print(f'SO7 {t} hover found: {found}', flush=True)
        if not found: return
        ms = rcview(w, found[0], found[1]); w.menu('Select Other'); w.settled(); lst = menus(w)
        print('   list:', lst, flush=True)
        hidden = [m for m in lst if 'edge' in m.lower()]
        if not hidden: return
        pick = hidden[-1]; w.menu(pick); w.settled(); s2 = state(w, t+'-2')
        w.key('ReturnKey'); w.settled(); s3 = state(w, t+'-3')
        d = w.save(); made = [i for i in d['items'] if i['name'] not in n0]
        print(f'   chose {pick!r}: {s2}\n   Return: {s3}\n   made: {[(i["name"], [pn.get("description") for pn in (i.get("pick_names") or [])], {k: v for k, v in i.items() if k in ("fillet","chamfer")}) for i in made]}', flush=True)
for tool in ('chamfer', 'fillet'): wrap(edge_hunt, tool)
