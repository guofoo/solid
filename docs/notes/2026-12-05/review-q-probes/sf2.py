from special import *
def sf2(sel, cmd, end):
    t=f'sf2-{sel}-{cmd.replace(" ","")}-{end}'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w)
        if sel=='two': two_selected(w)
        elif sel=='box2': row(w,'Box 2')
        elif sel=='face': w.click(*w.b2)
        elif sel=='fb': row(w,'Fillet 1'); rr(w,'Box 2',shift=True)
        b=state(w,t+'0'); n0=names_saved(w)
        w.press(cmd); d=state(w,t+'1'); btn=[x for x in w.buttons() if x in ('Apply','Cancel','OK','Finish')]
        if end=='escape': w.key('Escape')
        elif end=='cancel':
            if 'Cancel' in w.buttons(): w.press('Cancel')
            else: w.key('Escape')
        else: w.key('ReturnKey')
        w.settled(); a=state(w,t+'2'); n1=names_saved(w)
        print(f'SF2 {t}\n   before {b}\n   during {d} buttons={btn}\n   after  {a}\n   made={[n for n in n1 if n not in n0]}',flush=True)
cases=[('two','Fillet','escape'),('box2','Fillet','escape'),('box2','Fillet','return'),('box2','Mirror','escape'),('box2','Linear Pattern','escape'),
       ('face','Fillet','escape'),('face','Shell','escape'),('face','Shell','return'),('fb','Union','escape'),('fb','Cut','return'),('box2','Chamfer','cancel'),('two','Linear Pattern','escape')]
for c in cases:
    if len(sys.argv)>1 and sys.argv[1] not in '-'.join(c): continue
    wrap(sf2,*c)
