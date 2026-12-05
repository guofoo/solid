from so5 import *
def direct(tool, stage):
    t = f'so6-{tool}-{stage}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); n0 = names_saved(w)
        TOOLS5[tool](w)
        if stage == 1: w.click(*w.b1); w.settled()
        s1 = state(w, t+'-1'); w.click(*w.b2); w.settled(); s2 = state(w, t+'-2')
        w.key('ReturnKey'); w.settled(); s3 = state(w, t+'-3')
        d = w.save(); made = [i for i in d['items'] if i['name'] not in n0]
        print(f'SO6 {t}\n   before: {s1}\n   click top of Box 2: {s2}\n   Return: {s3}\n   made: {[(i["name"], [pn.get("description") for pn in (i.get("pick_names") or [])], {k: v for k, v in i.items() if k in ("mirror",)}) for i in made]}', flush=True)
for tool in ('fillet', 'mirror'):
    for stage in (0, 1): wrap(direct, tool, stage)
