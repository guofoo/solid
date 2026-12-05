from partial_build import *
from skew import show
from design import *
from copy import deepcopy
def term(w,label):
    row(w,label)
    def done():
        t=w.ui()
        if any(x in t for x in ['checking exact geometry','(checking)','updating...','Building exact']):return False
        b=re.findall(r'button "([^"]+)"',t)
        if label+' (failed)' in b:return ('failed',w.status(),w.texts('does not land','failed','volume'))
        m=re.search(r'(?:volume |, about )([0-9.]+) mm3',t)
        if m:return (m[1],w.status(),w.texts('copies','volume'))
    return w.until('exact volume or terminal failure for '+label,done)
def legacy(namedhole,namededge):
    orig=json.loads((WORK/'partial-author.solid').read_text())['items'];g=deepcopy(orig)
    if not namedhole:g[1].pop('pick_names',None)
    if not namededge:g[3].pop('pick_names',None)
    t=f'nested-{int(namedhole)}-{int(namededge)}';p=fixture(t,g)
    with opened(p,t) as w:
        print('ROOT',t,term(w,'Fillet 1'))
        print('INNER',term(w,'Linear Pattern 1'),rowinfo(w));w.rc('grab',f'out={WORK}/{t}-inner.png')
        row(w,'Fillet 1');w.press('Edges')
        w.until('resolved input for Edges',lambda:'Click an edge' in (w.status() or '') or 'did not build' in (w.status() or ''))
        print('EDGES',w.status(),rowinfo(w));w.press('Finish')
        print('AFTER',term(w,'Linear Pattern 1'),rowinfo(w))
        saved(w)
def ghost(offset):
    n='Mirror 1';t=f'ghost-{offset}';g=base()+[pattern()]
    g[1]['hole'].update(diameter=2.,at=dict(point=[-15.,20.,0.],normal=[0.,1.,0.]))
    g[2]['pattern'].update(spacing=12.)
    g.append(item(4,n,mirror=dict(source=3,plane='yz',whole_body=False,offset=float(offset),keep=True)))
    p=fixture(t,g)
    with opened(p,t) as w:
        print('GHOST',t,term(w,n),rowinfo(w));w.press('Top');w.press('Fit');snapframe(w,t);saved(w)
if __name__=='__main__':
    for h in (True,False):
        for e in (True,False):wrap(legacy,h,e)
    for off in (4,0,8):wrap(ghost,off)

