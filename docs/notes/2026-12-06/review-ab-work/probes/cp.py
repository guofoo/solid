import sys, shutil, os; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=300
from w import W, S
B=sys.argv[1]; tag=sys.argv[2]; os.makedirs(f'{S}/parts/cp42-{tag}',exist_ok=True)
print('# binary', B, tag, flush=True)
for src in sys.argv[3:]:
    n=os.path.basename(src); p=f'{S}/parts/cp42-{tag}/{n}'; shutil.copy(src,p)
    try:
        w=W(B,p,f'{S}/runs/cp-{tag}-{n}.log'); seq=w.settle(); v=w.volume(); w.save(); w.quit()
        print(f'{n}\t{v}\t{seq[-1][:100]}', flush=True)
    except AssertionError as e: print(f'{n}\tERROR {e}', flush=True)
