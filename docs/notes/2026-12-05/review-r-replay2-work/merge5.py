from merge2 import *
def watch(n):
    tag=f'm-watch-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.until('row words',lambda:'Row 5' in (w.status() or '') and 'Checking' not in (w.status() or ''))
        print('SEL',w.status(),flush=True)
        w.press('Circular Pattern'); seen=[]; t0=time.monotonic(); k=0
        while k<120:
            k+=1; st=w.status()
            if st not in seen: seen.append(st); print(f'  +{time.monotonic()-t0:5.1f}s',st,'| tree',tree(w,tag),flush=True)
        print('PANEL',[t for t in w.texts('makes nothing','holes cut','Hole copy')][:4],flush=True)
        w.key('Escape'); print('ESC',w.status(),tree(w,tag),flush=True)
if __name__=='__main__':
    for n in sys.argv[1:]: wrap(watch,n)
