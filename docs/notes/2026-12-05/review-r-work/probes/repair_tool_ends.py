from rim_identity import *
def run(ex):
    t='repick-'+ex;p=open_stage(t,'rim-missing')
    with opened(p,t) as w:
        w.press('Top');w.press('Fit');print('START',t,show(w,'Chamfer 1'),w.texts('lost','replace','edges')[-5:])
        w.press('Use Pick');print('USE',t,w.status(),four(w,t+'-use'))
        # Try the upper rim of the third Hole where the changed pocket now permits it to cut.
        for xy in ((8,-15),(6,-17),(4,-15),(6,-13)):
            point(w,*xy,(80,40,60));print('PICK',t,xy,w.status())
            if any(x in (w.status() or '').lower() for x in ('edge','rim')):break
        if ex=='use':w.press('Use Pick');print('APPLY',t,w.status());w.settled()
        if ex=='edges':
            row(w,'Chamfer 1');w.press('Edges');print('EDGES',t,w.status())
            w.until('lost rim named in Edges',lambda:any('lost' in x.lower() for x in w.texts('lost')))
            print('LOST',t,w.texts('lost')[-4:],w.buttons()[-14:]);row(w,'Hole 3')
        elif ex=='row':row(w,'Hole 3')
        elif ex=='plane':w.press('Plane')
        elif ex=='escape':w.key('Escape')
        elif ex=='empty':
            x,y,ww,hh=w.canvas();w.click(x+12,y+12)
        print('BEFORE DELETE',t,four(w,t+'-before'))
        w.press('Delete');print('DELETE',t,w.status(),[b for b in w.buttons() if b.startswith('Delete ') or b=='Cancel'])
        if 'Cancel' in w.buttons():w.press('Cancel')
        d=saved(w);print('TAIL',t,[(i['name'],i.get('chamfer'),i.get('pick_names')) for i in d['items'][-2:]])
if __name__=='__main__':
    for ex in ('row','plane','escape','empty','use','edges'):wrap(run,ex)

