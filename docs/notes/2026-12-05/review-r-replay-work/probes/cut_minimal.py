from cutter_skin import *
def run():
    t='minimum-cutter';p=fixture(t,[box(1,'Stock',40,20,30,(0,10,0)),box(2,'Pocket tool',10,12,10,(0,20,0))])
    with opened(p,t) as w:
        combine(w,'Cut','Stock','Pocket tool','Cut 1')
        saved(w)
    for route in ('row','face','menu'):
        t='minimum-cutter-'+route;q=open_stage(t,'minimum-cutter')
        with opened(q,t) as w:
            show(w,'Cut 1');w.key('Escape');w.press('Top');w.press('Fit')
            if route=='row':row(w,'Pocket tool')
            else:point(w,0,0,(40,20,30))
            print('FOUR',route,four(w,t))
            if route=='menu':
                xx,yy,ww,hh=w.canvas();w.rc('mouse','k=click',f'x={round(xx+ww/2)}',f'y={round(yy+hh/2)}','b=1','wait=1');w.menu('Delete this feature')
            else:w.press('Delete')
            print('DELETE',route,w.status(),w.texts('and what is built','goes with','Removed'))
            if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
            d=saved(w);print('STATE',route,[i['name'] for i in d['items']])
if __name__=='__main__':wrap(run)

