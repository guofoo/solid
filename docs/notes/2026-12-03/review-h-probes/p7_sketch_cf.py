import sys; sys.path.insert(0, '.')
from win import *
p = SCR / 'out/p7-sketch.solid'
p.write_text(json.dumps(dict(format='solid-document', version=10, units='mm', next_id=1, items=[])))
def sk(w):
    d = w.save(); s = next(i['sketch'] for i in d['items'] if 'sketch' in i)
    kinds = {}
    for c in s['curves']: kinds[c['type']] = kinds.get(c['type'], 0) + 1
    cons = {}
    for c in s['constraints']: cons[c['type']] = cons.get(c['type'], 0) + 1
    return kinds, cons, len(s.get('outlines', []))
def say(w, label):
    w.idle(); t = w.ui(); print(f'{label}: {st(t)}', flush=True)
with opened(p) as w:
    w.press('Sketch Front'); w.press('Rectangle'); w.point(-48, -32); w.point(48, 32); w.expect('1 closed outline'); w.key('Escape')
    print('start', sk(w))
    # S1 Sketch Fillet then Offset before any pick
    w.press('Sketch Fillet'); say(w, 'S1a Sketch Fillet'); w.press('Offset'); say(w, 'S1b Offset pressed')
    w.point(0, -32); say(w, 'S1c line clicked'); w.key('Escape'); say(w, 'S1d Escape'); print('  ', sk(w))
    # S2 Sketch Fillet r8 on a corner, Undo, Redo
    w.press('Sketch Fillet'); w.field(0, '8'); w.point(-48, -32); say(w, 'S2a corner'); w.point(48, -32); say(w, 'S2b corner 2')
    w.key('Escape'); print('  ', sk(w))
    w.press('Undo'); say(w, 'S2c Undo'); print('  ', sk(w)); w.press('Redo'); say(w, 'S2d Redo'); print('  ', sk(w))
    # S3 Sketch Fillet on a corner, then the same spot at once
    w.press('Sketch Fillet'); w.field(0, '4'); w.point(48, 32); say(w, 'S3a'); w.point(48, 32); say(w, 'S3b same spot'); w.key('Escape'); print('  ', sk(w))
    # S4 Offset 5 command-first, then Undo once
    w.press('Offset'); say(w, 'S4a Offset'); w.field(0, '5'); w.point(0, 32); say(w, 'S4b chain clicked'); w.key('ReturnKey'); say(w, 'S4c Return'); w.key('Escape')
    print('  ', sk(w)); w.press('Undo'); say(w, 'S4d Undo'); print('  ', sk(w))
    # S5 Horizontal: one point picked, then Escape; then Coincident one pick then Tangent
    w.press('Horizontal'); w.point(-48, 0); say(w, 'S5a Horizontal + line'); w.key('Escape'); print('  ', sk(w))
    w.press('Coincident'); w.point(0, 32); say(w, 'S5b Coincident one pick'); w.press('Tangent'); say(w, 'S5c Tangent pressed'); w.point(0, -32); say(w, 'S5d pick'); w.key('Escape'); print('  ', sk(w))
    # S6 Trim pressed, then Sketch Mirror pressed before a pick, then a click
    w.press('Trim'); w.press('Sketch Mirror'); say(w, 'S6a'); w.point(0, -32); say(w, 'S6b'); w.key('Escape'); say(w, 'S6c'); print('  ', sk(w))
    w.frame('p7-end')
