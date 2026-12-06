import sys, shutil, os, json; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
B=sys.argv[1]; os.makedirs(f'{S}/parts/rt',exist_ok=True)
for src in sys.argv[2:]:
    n=os.path.basename(src); p=f'{S}/parts/rt/{n}'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/rt-{n}.log'); seq=w.settle()
    v=w.volume(); w.save(); a=open(p,'rb').read(); w.save(); b=open(p,'rb').read()
    w.quit()
    o=open(src,'rb').read()
    print(f'{n}: open "{seq[-1][:70]}" vol {v} | same bytes as source: {a==o} | second save same: {a==b} | version {json.loads(o)["version"]}->{json.loads(a)["version"]}')
