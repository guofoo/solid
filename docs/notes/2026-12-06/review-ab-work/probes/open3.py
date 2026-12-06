import sys, shutil, os; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
B=sys.argv[1]; tag=sys.argv[2]
for src in sys.argv[3:]:
    n=os.path.basename(src); p=f'{S}/parts/new/{tag}-{n}'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/o-{tag}-{n}.log'); seq=w.settle(); print('SEQ',seq)
    rows=w.rows(); v=w.volume() if 'Part 1' in rows else None
    saved=''
    if tag=='head' and seq and seq[-1].startswith('Opened') and 'Untitled' not in w.ui():
        w.save(); a=open(p,'rb').read(); w.save(); b=open(p,'rb').read(); saved=f'| same bytes as source {a==open(src,"rb").read()} | second save same {a==b}'
    w.quit(); print(f'{tag} {n}: {seq[-1][:150]} | rows {len(rows)} {rows[:8]} | vol {v} {saved}')
