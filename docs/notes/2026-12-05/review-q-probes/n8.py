# Review Q part 1: N8, the face of a Boolean's tool, by Cut, Union and Intersect, by four routes,
# after Cancel and after Yes, to the saved file.
from lib import *

def fx(kind):
    S = box(1, 'Stock', 40, 20, 30, (0, 10, 0)); T = box(2, 'Pocket tool', 10, 12, 10, (0, 20, 0))
    if kind == 'cut': return [S, T, item(3, 'Cut 1', combine=dict(mode='cut', inputs=[1, 2]))], 'Top', 'Cut 1'
    if kind == 'union': return [S, T, item(3, 'Union 1', combine=dict(mode='union', inputs=[1, 2]))], 'Top', 'Union 1'
    if kind == 'intersect': return [S, T, item(3, 'Intersect 1', combine=dict(mode='intersect', inputs=[1, 2]))], 'Bottom', 'Intersect 1'
    if kind == 'cutfillet':
        return [box(1, 'Stock', 48, 22, 40, (0, 7, 0)), box(2, 'Cutter', 40, 20, 30, (0, 10, 0)),
                item(3, 'Tool fillet', fillet=dict(source=2, radius=6., edges=[])),
                item(4, 'Cut pocket', combine=dict(mode='cut', inputs=[1, 3]))], 'Top', 'Cut pocket'
    if kind == 'cutchain':  # a tool of several features: box, hole-less fillet, then a second box unioned
        return [S, box(2, 'Tool A', 10, 12, 10, (0, 20, 0)), box(3, 'Tool B', 6, 12, 6, (12, 20, 0)),
                item(4, 'Tool union', combine=dict(mode='union', inputs=[2, 3])),
                item(5, 'Cut 1', combine=dict(mode='cut', inputs=[1, 4]))], 'Top', 'Cut 1'

def case(kind, route, answer):
    items, view, result = fx(kind); t = f'n8-{kind}-{route}-{answer}'; p = fixture(t, items); before = [i['name'] for i in items]
    with opened(p, t) as w:
        show(w, result); w.key('Escape'); w.press(view); w.press('Fit')
        x, y = w.centre(); w.click(x, y)
        f = four(w, t)
        if route in ('key', 'shift'):
            said, q, qt = do_delete(w, route, answer)
        elif route == 'facemenu':
            ms = rcview(w, x, y); assert 'Delete this feature' in ms, ms
            w.menu('Delete this feature'); said = w.status(); q = question(w); qt = qtext(w)
            if q: w.press('Cancel') if answer == 'cancel' else w.press([b for b in q if not b.endswith(' only')][0])
        elif route == 'rowmenu':
            lit = f['lit'][0] if f['lit'] else result
            ms = rcrow(w, lit); w.menu('Delete'); said = w.status(); q = question(w); qt = qtext(w)
            if q: w.press('Cancel') if answer == 'cancel' else w.press([b for b in q if not b.endswith(' only')][0])
        w.settled(); after = names_saved(w); gone = [n for n in before if n not in after]
        print(f'CASE {t}: status={f["status"]!r} lit={f["lit"]} props={f["properties"]} | -> {said!r} Q={q} {qt} | gone={gone}', flush=True)

if __name__ == '__main__':
    kinds = sys.argv[1].split(',') if len(sys.argv) > 1 else ['cut', 'union', 'intersect', 'cutfillet', 'cutchain']
    routes = sys.argv[2].split(',') if len(sys.argv) > 2 else ['key', 'shift', 'facemenu', 'rowmenu']
    answers = sys.argv[3].split(',') if len(sys.argv) > 3 else ['cancel', 'yes']
    for k in kinds:
        for r in routes:
            for a in answers: wrap(case, k, r, a)
