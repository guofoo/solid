import sys, shutil, re, time; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; tag=sys.argv[2]
print('# binary', B, tag)
p=f'{S}/parts/sup-{tag}.solid'; shutil.copy(f'{S}/parts/enclosure.orig.solid',p)
w=W(B,p,f'{S}/runs/sup-{tag}.log'); w.settle()
w.save(f'{S}/parts/sup-{tag}-before.solid')
def rows(): return '|'.join(r for r in w.rows() if re.match(r'(Hole|Mirror)',r))
def seq():
    seen=[]; last=None; same=0; t0=time.monotonic()
    while same<60 and time.monotonic()-t0<180:
        u=w.ui(); st=(re.search(r'static_text "(.*)" 11,7\d\d ', u) or [None,''])[1]
        r='|'.join(x for x in re.findall(r'^    #[0-9a-f]+ button "([^"]*)"', u, re.M) if re.match(r'(Hole|Mirror)',x))
        cur=(st,r)
        if cur!=last: seen.append(cur); last=cur; same=0
        elif not re.search(r'checking|being built|[Bb]uilding', u): same+=1
    return seen
def toggle(row):
    w.press(row); w.settle(10)
    out=w.rc('ui','act','q=role=check_box name="Suppressed"','toggle','wait=1'); assert 'handled' in out, out
    for s in seq(): print('     ', s)
    print('   VOL', w.volume(), 'ROWS', rows())
print('== Suppress Hole 1'); toggle('Hole 1 (M3 tapped)')
print('== Unsuppress Hole 1'); toggle('Hole 1 (suppressed)')
w.save(f'{S}/parts/sup-{tag}-back.solid')
print('   bytes back = before:', open(f'{S}/parts/sup-{tag}-back.solid','rb').read()==open(f'{S}/parts/sup-{tag}-before.solid','rb').read())
m1=[r for r in w.rows() if r.startswith('Mirror 1')][0]
print('== Suppress Mirror 1'); toggle(m1)
m1=[r for r in w.rows() if r.startswith('Mirror 1')][0]
print('== Unsuppress Mirror 1'); toggle(m1)
w.save(f'{S}/parts/sup-{tag}-back2.solid')
print('   bytes back = before:', open(f'{S}/parts/sup-{tag}-back2.solid','rb').read()==open(f'{S}/parts/sup-{tag}-before.solid','rb').read())
w.quit()
