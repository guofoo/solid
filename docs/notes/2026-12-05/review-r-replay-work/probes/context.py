from design import *
def rcrow(w,label):
    t=w.ui();m=re.search(r'button "'+re.escape(label)+r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)',t);assert m,label
    x,y,ww,hh=map(int,m.groups());yy=y+hh//2
    for b in (1,2):
        for xx in (x+ww//2,x-6,45,34,10,x+ww+1):
            w.rc('mouse','k=move',f'x={xx}',f'y={yy}','wait=1')
            w.rc('click',f'x={xx}',f'y={yy}',f'b={b}','wait=1')
            menus=re.findall(r'menu_item "([^"]+)"',w.ui())
            if menus:print('MENU',label,b,xx,yy,menus);return menus
    print('NO MENU',label,w.status());return []
def trycase(tool,how):
    tag='context-'+tool.replace(' ','')+'-'+how
    if tool=='Edges':p=open_stage(tag,'extra-edge');a,b='Fillet 1','Hole 1'
    else:p=fixture(tag,[box(1,'First'),box(2,'Second',at=(60,10,0)),box(3,'Third',at=(120,10,0))]);a,b='First','Second'
    with opened(p,tag) as w:
        if tool=='Edges':row(w,a);w.press('Edges');w.until('edge editor ready',lambda:'Click an edge' in (w.status() or ''))
        elif tool=='Linear Pattern':w.key('Escape');w.press(tool);row(w,a)
        elif tool=='Plane':row(w,a);w.press('Plane')
        else:row(w,a)
        print('BEFORE',tag,four(w,tag+'-start'))
        menus=rcrow(w,b)
        if not menus:return
        if how=='escape':w.key('Escape');w.press('Delete')
        elif how=='delete':w.menu('Delete')
        else:w.menu('Rename');print('RENAME FOCUS',tag,[s for s in w.ui().splitlines() if 'focused' in s][:5])
        print('AFTER',tag,four(w,tag+'-after'),[v for v in w.buttons() if v.startswith('Delete ')])
        if 'Cancel' in w.buttons() and any(v.startswith('Delete ') for v in w.buttons()):w.press('Cancel')
        saved(w)
def start_edges():
    t='context-start-edges';p=open_stage(t,'extra-edge')
    with opened(p,t) as w:
        row(w,'Hole 1');menu=rcrow(w,'Fillet 1');assert 'Edit Edges' in menu;w.menu('Edit Edges');print('TOOL',w.status())
        w.until('edges confirmed',lambda:'Click an edge' in (w.status() or ''))
        row(w,'Hole 1');print('SELECT',four(w,t));w.press('Delete');print('DELETE',w.status(),[b for b in w.buttons() if b.startswith('Delete ')]);saved(w)
if __name__=='__main__':
    for tool in ('normal','Plane','Linear Pattern','Edges'):
        for how in ('delete','escape'):wrap(trycase,tool,how)
    wrap(start_edges)

