from special import *
def fx(kind):
    items = FX()
    if kind == 'failed': items[1]['fillet']['radius'] = 30.0
    if kind == 'suppressed': items[1]['suppressed'] = True
    return items
def walk(kind, how):
    t = f'st-{kind}-{how}'; p = fixture(t, fx(kind))
    with opened(p, t) as w:
        w.settled(); calibrate(w)
        if kind == 'rolledback':
            rcrow(w, 'Fillet 1'); w.menu('Roll Back'); w.settled()
        names = [m for m in re.findall(r'button "((?:Box|Fillet|Sketch)[^"]*)"', w.ui())]
        print(f'ST {t} rows: {names} status={w.status()!r}', flush=True)
        if how == 'select':
            rr(w, 'Fillet 1')
        elif how == 'face':
            w.click(*w.b1)
        elif how == 'pick':   # Linear Pattern takes the row, then Escape
            w.press('Linear Pattern'); rr(w, 'Fillet 1'); print('   picked:', state(w, t+'p'), flush=True); w.key('Escape')
        w.settled(); print('   before Delete:', state(w, t), flush=True)
        said, q, qt = do_delete(w, 'key', 'cancel'); print('   Delete ->', repr(said), q, qt[:1], 'saved=', names_saved(w), flush=True)
        if not q and 'Select something' in (said or ''):
            said, q, qt = do_delete(w, 'shift', 'cancel'); print('   Shift+Delete ->', repr(said), q, qt[:1], 'saved=', names_saved(w), flush=True)
if __name__ == "__main__":
  for kind in ('failed', 'suppressed', 'rolledback'):
    for how in ('select', 'face', 'pick'): wrap(walk, kind, how)
