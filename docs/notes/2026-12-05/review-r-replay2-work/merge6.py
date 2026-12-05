from merge2 import *
def quick(n, app_label):
    tag=f'm-quick-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); print('SEL',w.status(),flush=True)
        w.press('Circular Pattern'); seen=[]; t0=time.monotonic(); k=0
        while k<150:
            k+=1; st=w.status()
            if st not in seen: seen.append(st); print(f'  +{time.monotonic()-t0:5.1f}s',st,'| tree',tree(w,tag),'| rows',[b for b in w.buttons() if b.startswith(('Row 5','Circular'))],flush=True)
        w.key('Escape'); print('ESC',w.status(),tree(w,tag),flush=True)
        print('   saved items',[i['name'] for i in saved(w)['items']],flush=True)
if __name__=='__main__':
    for n in sys.argv[1:]: wrap(quick,n,'')
