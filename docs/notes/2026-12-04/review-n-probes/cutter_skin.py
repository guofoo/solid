from tool_branch import *
def create(t):
    return fixture(t,[box(1,'Stock',48,22,40,(0,7,0)),box(2,'Cutter',40,20,30,(0,10,0)),item(3,'Tool fillet',fillet=dict(source=2,radius=6.,edges=[])),item(4,'Cut pocket',combine=dict(mode='cut',inputs=[1,3]))])
def run(ex):
    t='cutter-skin-'+ex;p=create(t)
    with opened(p,t) as w:
        print('BODY',t,show(w,'Cut pocket'));w.key('Escape');w.press('Top');w.press('Fit')
        for x,z in ((1,0),) if ex.startswith('flat') else ((1,12.2),(1,11.5),(1,13),(1,10.5),(1,12.7)):
            point(w,x,-z,(48,22,40));print('PICK',t,x,z,w.status())
            if 'fillet' in (w.status() or '').lower():break
        print('BEFORE',t,w.texts('selected','fillet')[-8:],four(w,t+'-frame'))
        if ex.endswith('row'):row(w,'Tool fillet' if ex.startswith('fillet') else 'Cutter')
        if ex.endswith('context'):
            # Right-click the same place using the remote even if picked already.
            xx,yy,ww,hh=w.canvas();a=radians(16);scale=hh*sin(min(atan(tan(a)*ww/hh),a))/(1.08*tan(a)*hypot(48,22,40))
            X=round(xx+ww/2+x*scale);Y=round(yy+hh/2+z*scale)
            w.rc('mouse','k=click',f'x={X}',f'y={Y}','b=1','wait=1');print('MENU',t,re.findall(r'menu_item "([^"]+)"',w.ui()))
            if 'menu_item "Delete this feature"' in w.ui():w.menu('Delete this feature')
            else:w.key('Escape')
        else:w.press('Delete')
        print('RECEIPT',t,w.status(),w.texts('and what','only','goes','Removed')[-6:],[b for b in w.buttons() if b.startswith('Delete ') or b=='Cancel'])
        if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
        d=saved(w);print('END',t,[i['name'] for i in d['items']])
if __name__=='__main__':
    for ex in ('fillet','flat','fillet-row','flat-row','fillet-context','flat-context'):wrap(run,ex)

