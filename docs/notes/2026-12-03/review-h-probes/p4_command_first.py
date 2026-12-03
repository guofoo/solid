import sys; sys.path.insert(0, '.')
from win import *
p = copy(SCR / 'fx/hole-fillet-chamfer.solid', 'p4-cf.solid')
with opened(p) as w:
    w.idle(); w.press('Top'); w.idle()
    # A: Linear Pattern pressed, Hole 1 picked, then Fillet pressed.
    w.press('Linear Pattern'); show(w, 'A1 LP pressed')
    w.press('Hole 1'); show(w, 'A2 Hole 1 picked')
    w.press('Fillet'); t = show(w, 'A3 Fillet pressed')
    w.key('Escape'); show(w, 'A4 Escape')
    if 'Fillet 2' in w.ui():
        w.press('Undo'); show(w, 'A5 Undo')
    # B: Fillet pressed, an edge picked, then Chamfer pressed.
    w.key('Escape')
    w.press('Fillet'); show(w, 'B1 Fillet pressed')
    mm(w, 50, 0); show(w, 'B2 edge x=50 picked')
    w.press('Chamfer'); show(w, 'B3 Chamfer pressed')
    w.key('Escape'); show(w, 'B4 Escape')
    while 'Chamfer 2' in w.ui() or 'Fillet 2' in w.ui():
        w.press('Undo'); show(w, 'B5 Undo')
    # C: Fillet, edge, Escape: nothing left
    w.press('Fillet'); mm(w, 50, 0); show(w, 'C1 edge'); w.key('Escape'); show(w, 'C2 Escape')
    # D: Fillet, edge, Return; Undo; Redo
    w.press('Fillet'); mm(w, 50, 0); w.key('ReturnKey'); show(w, 'D1 Return')
    w.key('Escape'); show(w, 'D2 Escape')
    w.press('Undo'); show(w, 'D3 Undo'); w.press('Redo'); show(w, 'D4 Redo'); w.press('Undo'); show(w, 'D5 Undo')
    # E: Fillet, the same edge twice, Return
    w.key('Escape'); w.press('Fillet'); mm(w, 50, 0); show(w, 'E1'); mm(w, 50, 0); show(w, 'E2 same edge again'); w.key('ReturnKey'); show(w, 'E3 Return')
    w.key('Escape')
    while any(n in w.ui() for n in ('Fillet 2', 'Chamfer 2')):
        w.press('Undo'); show(w, 'E4 Undo')
    # F: a wrong-kind selection left over (Hole 1 row selected), then Shell
    w.press('Hole 1'); w.expect('text_field ="Hole 1"'); w.press('Shell'); show(w, 'F1 Shell with Hole 1 selected')
    w.key('Escape'); show(w, 'F2 Escape')
    while 'Shell 1' in w.ui():
        w.press('Undo'); show(w, 'F3 Undo')
    # G: Rib with nothing, then Extrude Cut
    w.key('Escape'); w.press('Rib'); show(w, 'G1 Rib'); w.press('Extrude Cut'); show(w, 'G2 Extrude Cut'); w.key('Escape'); show(w, 'G3 Escape')
    # H: Linear Pattern, Hole 1, a direction edge (z=-30 bottom edge is hidden; use top x=50 edge along z), Return, Undo
    w.press('Linear Pattern'); w.press('Hole 1'); mm(w, 50, 0); show(w, 'H1 direction edge'); w.key('ReturnKey'); show(w, 'H2 Return')
    w.key('Escape'); show(w, 'H3')
    w.press('Undo'); show(w, 'H4 Undo')
    d = w.save(); print([(i['name']) for i in d['items']])
