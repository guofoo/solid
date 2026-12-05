from special import *
def go():
    t='mir'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); w.click(*w.b2); w.settled(); w.press('Mirror'); w.settled()
        d=w.save(); print('MIR', w.status(), [(i['name'], i.get('mirror'), [pn.get('description') for pn in i.get('pick_names') or []]) for i in d['items'] if 'Mirror' in i['name']], flush=True)
wrap(go)
