from design import *
p=WORK/'block.solid';shutil.copy(p,WORK/'block-default-z.solid')
with opened(p,'block-axis') as w:
    w.settled();row(w,'Linear Pattern 1');pfields(w);enter(w,1,'X');w.settled();pfields(w);print('ROW',w.pressp('Linear Pattern 1'),w.status(),w.texts('copies','off the part','nothing'));v(w);w.press('Top');w.press('Fit');snapframe(w,'block-top-x');collect(w,'Linear Pattern 1')

