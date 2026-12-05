from design import *
t='bushing';p=open_stage(t,'bushing-04')
with opened(p,t) as w:
    v(w,'Hole 1');w.key('Escape');w.press('Circular Pattern');row(w,'Hole 1');pfields(w)
    i=next(i for i,(_,v0) in enumerate(fields(w.ui())) if v0=='6');typ(w,i,'4');w.press('Apply');print('APPLY',w.status())
    expect_row(w,'Circular Pattern 1');v(w,'Circular Pattern 1');print('COUNT',w.texts('copies','lands','nothing'),w.pressp('Circular Pattern 1'));w.press('Top');w.press('Fit');snapframe(w,'bushing-top');collect(w,'Circular Pattern 1')

