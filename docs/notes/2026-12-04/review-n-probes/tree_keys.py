from design import *
def point_focus(w,n):
    m=re.search('#([0-9a-f]+) button "'+re.escape(n)+r'(?: \([^)"]+\))?" focusable',w.ui());assert m,n
    print('FOCUS',n,w.rc('ui','act','node='+m[1],'focus','wait=1'));return m[1]
def keys(tool,k):
    tag='keyrow-'+tool+'-'+k;p=open_stage(tag,'extra-edge') if tool=='Edges' else fixture(tag,[box(1,'First'),box(2,'Second',at=(60,10,0))])
    with opened(p,tag) as w:
        a,b=('Fillet 1','Hole 1') if tool=='Edges' else ('First','Second')
        row(w,a)
        if tool=='Edges':w.press('Edges');w.until('edge editor ready',lambda:'Click an edge' in (w.status() or ''))
        elif tool=='Plane':w.press('Plane')
        point_focus(w,b);print('FOCUSED',k,[s.strip() for s in w.ui().splitlines() if 'focused' in s][:3])
        if k=='TabReturn':w.key('Tab');w.key('ReturnKey')
        elif k=='ArrowDown':w.key('ArrowDown')
        else:w.key(k)
        print('AFTERKEY',tag,four(w,tag));w.key('Delete');print('DELETED',w.status(),[b for b in w.buttons() if b.startswith('Delete ')])
        if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
        saved(w)
def name(tool,ex):
    t='visit-field-'+tool.replace(' ','')+'-'+ex;p=WORK/(t+'.solid')
    if tool=='Use Pick':shutil.copy(ROOT/'docs/notes/2026-12-03/review-l-probes/win/face-line.solid',p);selected='Sketch 1'
    else:p=fixture(t,base());selected='Plate'
    with opened(p,t) as w:
        row(w,selected);w.press(tool);print('VISIT',t,w.status(),fields(w.ui())[:4])
        f=fields(w.ui())
        if not f or f[0][1]!=selected:print('HIDDEN',t);return
        typ(w,0,'Renamed in visit');w.key('ReturnKey');print('RENAMED',t,w.status(),[b for b in w.buttons() if 'Renamed' in b]);w.save()
        if ex=='empty':empty(w)
        else:w.key('Escape')
        print('END',t,four(w,t));w.press('Delete');print('REMOVES',w.status(),[b for b in w.buttons() if b.startswith('Delete ')])
        if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
        saved(w)
if __name__=='__main__':
    for tool in ('Plane','Edges','normal'):
        for k in ('ArrowDown','ReturnKey','Space','TabReturn'):wrap(keys,tool,k)
    for tool in ('Plane','Use Pick'):
        for ex in ('empty','escape'):wrap(name,tool,ex)

