from special import *
def notes(w): return [m for m in re.findall(r'static_text "([^"]*)" (?:1083|11),', w.ui()) if m.startswith(('Selected','Picked'))]
def go():
    t='f4'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.click(*w.b2); w.settled(); print('F4 face selected:', notes(w), flush=True)
        w.click(*w.b1, shift=True); w.settled(); print('F4 two faces selected:', notes(w), flush=True)
        w.key('Escape'); w.press('Shell'); w.click(*w.b2); w.settled(); print('F4 Shell with a pick:', notes(w), flush=True)
        w.key('Escape'); w.press('Linear Pattern'); row(w,'Box 2'); w.settled(); print('F4 Linear with Box 2 picked:', notes(w), flush=True)
wrap(go)
