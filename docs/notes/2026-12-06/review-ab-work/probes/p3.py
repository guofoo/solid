import sys, shutil, os, re; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
B=sys.argv[1]; tag=sys.argv[2]
for src in sys.argv[3:]:
    n=os.path.basename(src); p=f'{S}/parts/p3/{tag}-{n}'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/p3-{tag}-{n}.log'); seq=w.settle()
    rows=w.rows(); v=w.volume()
    texts=[t for t in re.findall(r'static_text "([^"]*)"', w.ui()) if re.search(r'cut|copies|holes|omit|left out|lands', t)]
    w.quit(); print(f'{tag} {n}: vol {v} | rows {rows} | {texts[:3]} | last status {seq[-1][:200]}')
