# Replay step 2: every entry of each menu, with a tool open and a pick held; then Return.
from special import *
import sys
def setup(w, tool):
    if tool == 'shell': w.press('Shell'); w.click(*w.b1)
    elif tool == 'linear': w.press('Linear Pattern'); row(w, 'Box 2')
    elif tool == 'plane': w.press('Plane'); w.click(*w.b1, shift=True)
    w.settled()
def open_menu(w, which):
    if which == 'face': return rcview(w, *w.b2)
    if which == 'row': return rcrow(w, 'Fillet 1')
    if which == 'heading': return rcrow(w, 'Part 2')
    if which == 'empty':
        x, y, ww, hh = w.canvas(); return rcview(w, x+15, y+hh-15)
def entries(tool, which):
    t = f'am-{tool}-{which}-list'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); setup(w, tool); return open_menu(w, which)
def one(tool, which, entry):
    t = f'am-{tool}-{which}-{re.sub("[^A-Za-z]", "", entry)[:20]}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); n0 = names_saved(w); setup(w, tool)
        s0 = w.status(); ms = open_menu(w, which)
        if entry not in ms: print(f'AM {t}: entry missing from {ms}', flush=True); return
        w.menu(entry); w.settled()
        extra = ''
        if entry == 'Rename': w.key('Escape'); extra = ' (Escape after Rename)'
        if question(w): extra = f' (question {qtext(w)[:1]}, Cancel)'; w.press('Cancel')
        if menus(w): extra += f' (list {menus(w)}, Escape)'; w.key('Escape')
        s1 = state(w, t+'-1')
        w.key('ReturnKey'); w.settled(); s2 = state(w, t+'-2'); n1 = names_saved(w)
        print(f'AM {t}: [{entry}]{extra}\n   after: {s1}\n   Return: {s2}\n   file: made={[n for n in n1 if n not in n0]} lost={[n for n in n0 if n not in n1]}', flush=True)
if __name__ == '__main__':
    for spec in sys.argv[1:]:
        tool, which = spec.split(':')
        ms = []
        try: ms = entries(tool, which)
        except Exception as e: print('AM list error', tool, which, repr(e)[:200], flush=True)
        print(f'AM LIST {tool} {which}: {ms}', flush=True)
        for e in ms: wrap(one, tool, which, e)
