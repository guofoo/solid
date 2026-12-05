from tolerance import *
from roundtrip import run as rt
def run_ui(r,h):
    tag=f'tolerance-commands-{r:g}';rows=part(r,h,.001)[:2];p=fixture(tag,rows)
    with opened(p,tag) as w:
        print('SEED',show(w,'Hole 1'));w.key('Escape');w.press('Linear Pattern');row(w,'Hole 1');print('FORM',fields(w.ui()))
        typ(w,1,'2');typ(w,0,'0.00001');w.press('Apply');expect_row(w,'Linear Pattern 1');print('APPLIED',show(w,'Linear Pattern 1'),w.texts('Spacing','nothing','volume'));saved(w)
    with opened(p,tag+'-reopened') as w:
        print('REOPENED',show(w,'Linear Pattern 1'),fields(w.ui())[:3])
    rt(tag)
if __name__=='__main__':
    for r,h in ((5.,200.),(50.,1000.)):wrap(run_ui,r,h)

