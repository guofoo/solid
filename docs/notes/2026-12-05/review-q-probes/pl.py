from special import *
def go():
    t='pl'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); row(w,'Box 2'); w.press('Plane'); w.settled(); print('PL cancel shown:', 'Cancel Plane' in w.buttons(), flush=True)
        print('PL pressed:', state(w,t+'1'), [m for m in re.findall(r'static_text "([^"]*)" 1083,', w.ui()) if m.startswith(('Picked','Selected'))], flush=True)
        if 'noreturn' not in __import__('sys').argv:
            w.key('ReturnKey'); w.settled(); print('PL Return:', state(w,t+'2'), 'Cancel Plane' in w.buttons(), names_saved(w), flush=True)
        w.key('Escape'); w.settled(); print('PL Escape:', state(w,t+'3'), 'Cancel Plane' in w.buttons(), flush=True); w.key('Escape'); w.settled(); print('PL Escape 2:', state(w,t+'4'), flush=True)
if __name__ == "__main__": wrap(go)
