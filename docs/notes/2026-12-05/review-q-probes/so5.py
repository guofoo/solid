# Replay: Select Other at each stage of each tool that holds picks, then Return; what is built is what was picked?
from special import *
import sys
TOOLS5 = dict(fillet=lambda w: w.press('Fillet'), chamfer=lambda w: w.press('Chamfer'), shell=lambda w: w.press('Shell'),
              hole=lambda w: w.press('Hole'), plane=lambda w: w.press('Plane'), mirror=lambda w: w.press('Mirror'),
              linear=lambda w: w.press('Linear Pattern'), measure=lambda w: w.press('Measure'))
def run(tool, stage, pick_index):
    t = f'so5-{tool}-{stage}-{pick_index}'; p = fixture(t, FX())
    with opened(p, t) as w:
        w.settled(); show(w, 'Fillet 1'); calibrate(w); n0 = names_saved(w)
        TOOLS5[tool](w)
        if stage == 1:
            if tool == 'linear' or tool == 'mirror': row(w, 'Box 1') if tool == 'linear' else None
            w.click(*w.b1, shift=(tool == 'plane')) if tool not in ('linear',) else None
            w.settled()
        s1 = state(w, t+'-1')
        ms = rcview(w, *w.b2)
        if 'Select Other' not in ms: print(f'SO5 {t}: face menu {ms}', flush=True); return
        w.menu('Select Other'); w.settled(); lst = menus(w)
        if len(lst) <= pick_index: print(f'SO5 {t}: list {lst}', flush=True); w.key('Escape'); return
        chosen = lst[pick_index]; w.menu(chosen); w.settled(); s2 = state(w, t+'-2')
        w.key('ReturnKey'); w.settled(); s3 = state(w, t+'-3')
        d = w.save(); made = [i for i in d['items'] if i['name'] not in n0]
        print(f'SO5 {t}\n   before: {s1}\n   chose {chosen!r}: {s2}\n   Return: {s3}\n   made: {[(i["name"], [pn.get("description") for pn in (i.get("pick_names") or [])], {k: v for k, v in i.items() if k in ("fillet","chamfer","shell","hole","plane","mirror","pattern")}) for i in made]}', flush=True)
if __name__ == '__main__':
    for tool in (sys.argv[1:] or list(TOOLS5)):
        for stage in (0, 1):
            for k in (0, 1): wrap(run, tool, stage, k)
