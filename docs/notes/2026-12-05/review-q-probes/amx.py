from allmenus import *
def go(entry):
    t = 'amx-'+re.sub('[^A-Za-z]','',entry); p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); n0 = names_saved(w); setup(w, 'shell')
        print('AMX', entry, 'before:', w.status(), flush=True)
        rcview(w, *w.b2); w.menu(entry); s_now = w.status(); w.settled(); s_later = w.status()
        d = w.save(); made = [(i['name'], i.get('shell') or i.get('hole') or i.get('plane'), [pn.get('description') for pn in i.get('pick_names') or []]) for i in d['items'] if i['name'] not in n0]
        print(f'   at once: {s_now!r}\n   settled: {s_later!r}\n   made: {made}', flush=True)
for e in ('Shell', 'Hole', 'Plane', 'Sketch on Face'): wrap(go, e)
