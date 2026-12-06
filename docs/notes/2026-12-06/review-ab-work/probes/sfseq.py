import sys, shutil, os, re, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; tag=sys.argv[2]
print('# binary', B, 'commit', {'bin-head':'fbd91829','bin-seedoff':'d87e5bde','bin-v034':'ae3904c6'}.get(os.path.basename(B)))
for src in sys.argv[3:]:
    n=os.path.basename(src); p=f'{S}/parts/{tag}-{n}'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/sfseq-{tag}-{n}.log')
    w.press('Part 1')
    seen=[]; last=None; same=0
    import time; t0=time.monotonic()
    while same<60 and time.monotonic()-t0<180:
        u=w.ui()
        st=(re.search(r'static_text "(.*)" 11,7\d\d ', u) or [None,''])[1]
        rows='|'.join(r for r in re.findall(r'^    #[0-9a-f]+ button "([^"]*)"', u, re.M) if re.match(r'(Hole 1|Mirror)',r))
        vol=(re.search(r'volume ((?:about )?[0-9.]+) mm3', u) or [None,None])[1]
        props=[t for t in re.findall(r'static_text "([^"]*)"', u) if re.search(r'fail|left out|built',t) and t!=st][:2]
        cur=(st,rows,vol,tuple(props))
        if cur!=last: seen.append(cur); last=cur; same=0
        elif not re.search(r'checking|being built|[Bb]uilding', u): same+=1
    w.quit()
    print(f'== {tag} {n}')
    for s in seen: print('   ', s)
