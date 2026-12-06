"""Review R fifth read: ten parts with copies partly over earlier cuts; hand figure by exact slicing along x."""
import json, math, sys, shutil, re
from pathlib import Path
BASE='/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-work/parts/over-deep-pocket.solid'
R=2.0; DEPTH=5.0
def F(u): u=max(-R,min(R,u)); return 0.5*(u*math.sqrt(max(R*R-u*u,0))+R*R*math.asin(u/R))
def union(C):
    bps={-40,-5,5,40}
    for c in C: bps|={c-R,c+R}
    for a in C:
        for b in C:
            if a<b and b-a<2*R: bps.add((a+b)/2)
    bps=sorted(bps); tot=0
    for lo,hi in zip(bps,bps[1:]):
        m=(lo+hi)/2
        if abs(m)<5 or abs(m)>40: continue
        cs=[c for c in C if abs(m-c)<R]
        if not cs: continue
        c=max(cs,key=lambda c:R*R-(m-c)**2); tot+=2*(F(hi-c)-F(lo-c))
    return tot
def hand(xs):
    cut=[]; prev=0
    for i in range(len(xs)):
        a=union(xs[:i+1]); cut.append(DEPTH*(a-prev)); prev=a
    n=sum(1 for v in cut if v>=5e-4)
    return n, 63200-DEPTH*prev, [ (x,round(v,4)) for x,v in zip(xs,cut) if v<5e-4]
# repeats: ('lin',spacing,count) along x; ('mir',offset); ('circ',cx) = 2 about Y through (cx,0,0)
def apply(xs,op):
    if op[0]=='lin': return [x+k*op[1] for k in range(op[2]) for x in xs]
    if op[0]=='mir': return xs+[2*op[1]-x for x in xs]
    if op[0]=='circ': return xs+[2*op[1]-x for x in xs]
PARTS={
 'p01-row3':   (-20,3,3,[]),
 'p02-row4':   (-20,1.5,4,[]),
 'p03-lin-row':(-20,20,2,[('lin',3,3)]),
 'p04-mir-row':(-20,20,2,[('mir',-9)]),
 'p05-circ-row':(-20,20,2,[('circ',-9.5)]),
 'p06-mir-lin':(-20,20,2,[('lin',11,3),('mir',0)]),
 'p07-lin-mir':(-20,20,2,[('mir',-9),('lin',1,2)]),
 'p08-circ-lin':(-20,20,2,[('lin',3,2),('circ',-15)]),
 'p09-mir-circ':(-20,20,2,[('circ',-15),('mir',-12)]),
 'p10-lin-lin':(-20,20,2,[('lin',2.5,2),('lin',1.25,2)]),
}
def doc(x0,s,n,ops):
    d=json.load(open(BASE))
    h=d['items'][3]['hole']; h['at']['point']=[float(x0),20.0,0.0]
    p=d['items'][4]['pattern']; p['spacing']=float(s); p['count']=n
    nid=6; src=5; base=dict(suppressed=False,position=[0.0,0.0,0.0],rotation=[0.0,0.0,0.0],color=[204,176,136],visible=True)
    names=[]
    for op in ops:
        if op[0]=='lin': it=dict(id=nid,name=f'Linear Pattern {nid}',pattern=dict(source=src,whole_body=False,type='linear',axis='x',spacing=float(op[1]),count=op[2]),**base)
        elif op[0]=='mir': it=dict(id=nid,name=f'Mirror {nid}',mirror=dict(source=src,whole_body=False,plane='yz',offset=float(op[1]),keep=True),**base)
        else: it=dict(id=nid,name=f'Circular Pattern {nid}',pattern=dict(source=src,whole_body=False,type='circular',axis='y',center=[float(op[1]),0.0,0.0],angle=360.0,count=2),**base)
        d['items'].append(it); names.append(it['name']); src=nid; nid+=1
    d['next_id']=nid
    return d,(names[-1] if names else 'Row 5')
if __name__=='__main__':
    out=Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/ten')
    for k,(x0,s,n,ops) in PARTS.items():
        xs=[x0+i*s for i in range(n)]
        for op in ops: xs=apply(xs,op)
        d,last=doc(x0,s,n,ops); json.dump(d,open(out/(k+'-src.solid'),'w'))
        c,v,left=hand(xs)
        print('HAND',k,last,'|',f'{c} of {len(xs)}','|',f'{v:.3f}','| left out',left,'| drills',xs)
