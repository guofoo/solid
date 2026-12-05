from special import *
def insk(tool, after):
    t=f'insk-{tool.replace(" ","")}-{after}'; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); row(w,'Sketch 1'); w.press('Edit Sketch')
        w.press(tool); s1=w.status(); row(w,'Box 2'); s2=state(w,t+'1')
        if after=='escape': w.key('Escape')
        elif after=='finish':
            if 'Finish Sketch' in w.buttons(): w.press('Finish Sketch')
        w.settled(); s3=state(w,t+'2'); insk_open='Finish Sketch' in w.buttons()
        said,q,qt=do_delete(w,'key','cancel'); after_names=names_saved(w)
        print(f'INSK {t}: tool-> {s1!r}\n   row Box 2 -> {s2}\n   {after} -> {s3} sketch open={insk_open}\n   Delete -> {said!r} {q} saved={after_names}',flush=True)
for tool in ('Linear Pattern','Fillet','Mirror','Revolve Cut'):
    for after in ('escape','finish'): wrap(insk,tool,after)
