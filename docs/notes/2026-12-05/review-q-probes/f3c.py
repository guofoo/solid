from special import *
def go(tool):
    t='f3c-'+tool; p=fixture(t,FX())
    with opened(p,t) as w:
        w.settled(); show(w,'Fillet 1'); calibrate(w); row(w,'Box 2'); w.press(tool)
        print('F3C', tool, [l.strip()[:150] for l in w.ui().splitlines() if 'text_field' in l][:6], flush=True)
        w.rc('grab', f'out={WORK}/f3c-{tool}.png'); print('   frame', WORK/f'f3c-{tool}.png', flush=True)
for tool in ('Plane','Mirror'): wrap(go,tool)
