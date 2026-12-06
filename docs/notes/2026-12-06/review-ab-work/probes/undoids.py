import sys, shutil, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; tag=sys.argv[2]
p=f'{S}/parts/uid-{tag}.solid'; shutil.copy(f'{S}/parts/p3/terrace-command.solid',p)
w=W(B,p,f'{S}/runs/uid-{tag}.log'); w.settle(); w.save(f'{S}/parts/uid-{tag}-before.solid')
w.press('Sketch 1'); w.settle(10); w.press('Edit Sketch'); w.settle(10)
w.press('Circle'); w.point(0,-30); w.field(0,'40',enter=True); w.settle()
w.press('Finish Sketch'); w.settle()
for i in range(6): w.press('Undo'); w.settle(10)
w.save(f'{S}/parts/uid-{tag}-after.solid'); w.quit()
a=open(f'{S}/parts/uid-{tag}-before.solid','rb').read(); b=open(f'{S}/parts/uid-{tag}-after.solid','rb').read(); print(tag,'Undo bytes = before:', a==b)
