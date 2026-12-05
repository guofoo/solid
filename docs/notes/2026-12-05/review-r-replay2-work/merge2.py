"""Review R second replay: the merge with picks, on the window."""
import sys, shutil
from design import *
import pngread as P
SRC='/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-work/parts/over-deep-pocket.solid'
n=[0]
def tree(w,tag):
    n[0]+=1; f=WORK/f'{tag}-{n[0]}.png'; w.rc('grab',f'out={f}'); img=P.read(str(f)); out=[]
    for m in re.finditer(r'button "([^"]*)" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)',w.ui()):
        name,x,y,ww,hh=m[1],*map(int,m.groups()[1:])
        if x<230 and 170<y<760:
            k=P.kind(P.px(img,4,y+hh//2))
            if k!='plain': out.append(f'{name}={k}')
    return out
def props(w):
    return [t for t in w.texts('cut','failed','lands','copy') if '1154' not in t][:4]
def state(w,tag,what):
    print(f'{what:28s}| status: {w.status()} | tree: {tree(w,tag)}',flush=True)
def start(tag):
    p=WORK/(tag+'.solid'); shutil.copy(SRC,p); return p
def visit(ending):
    tag='m-'+ending
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.until('row words',lambda:'Row 5' in (w.status() or '') and 'Checking' not in (w.status() or ''))
        state(w,tag,'Row 5 selected')
        w.press('Circular Pattern'); state(w,tag,'Circular Pattern open')
        if ending=='escape': w.key('Escape')
        elif ending=='tool': w.press('Fillet'); state(w,tag,'Fillet open'); w.key('Escape')
        elif ending=='menu': w.press('Top'); state(w,tag,'after Top (view)'); w.press('Measure'); state(w,tag,'after Measure'); w.key('Escape')
        elif ending=='delete':
            w.press('Delete'); state(w,tag,'Delete asked'); print('   buttons',[b for b in w.buttons() if b in ('Cancel','Delete','Delete Feature','Keep')],flush=True)
            w.press('Cancel')
        state(w,tag,f'after {ending}')
        if ending=='delete' and 'Circular' in (w.status() or ''): w.key('Escape'); state(w,tag,'then Escape')
        r=w.pressp('Row 5'); state(w,tag,'Row 5 pressed again')
        print('   saved items',[i['name'] for i in saved(w)['items']],flush=True)
def face_and_row():
    tag='m-face-row'
    with opened(start(tag),tag) as w:
        w.settled(); w.press('Top'); w.press('Fit')
        w.pressp('Hole 3'); state(w,tag,'Hole 3 selected')
        x,y,ww,hh=w.canvas(); hit=None
        for dx in range(-int(ww*.3),int(ww*.3),12):
            xx=x+ww//2+dx; yy=y+hh//2+int(hh*.12)
            w.rc('mouse','k=move',f'x={xx}',f'y={yy}','wait=1'); st=w.status() or ''
            if 'face' in st.lower() and 'Hole' not in st and 'Pocket' not in st: hit=(xx,yy,st); break
        print('   hover',hit,flush=True); assert hit
        w.click(hit[0],hit[1],shift=True); state(w,tag,'Hole 3 + face (shift)')
        w.press('Linear Pattern'); state(w,tag,'Linear Pattern open')
        print('   fields',[x[1] for x in fields(w.ui())][:6],flush=True)
        w.key('ReturnKey'); state(w,tag,'after Return')
        d=saved(w); print('   last item',{k:v for k,v in d['items'][-1].items() if k in ('name','pattern')},flush=True)
        w.key('Escape'); state(w,tag,'after Escape')
if __name__=='__main__':
    for a in (sys.argv[1:] or ['escape','tool','menu','delete','face']):
        wrap((lambda a: face_and_row() if a=='face' else visit(a)), a)
