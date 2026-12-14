from rollcut import *
def observe(label,route):
    with window('decisive-'+label+'-'+route,source=cut(),tag=label=='tag',binary=r/'base/target/release' if label=='base' else None) as w:
        if route!='fast':
            pick(w,'Cut 2')
            snap(w,'initial',True,wait(w.ui,lambda t:settled(t) and ('volume ' in t or 'failed' in t),'cut body'))
        if route=='checked':
            edit(w)
            final(w,'checked')
            act(w,'Finish Sketch')
        if route!='normal':
            pick(w,'Cut 2')
            act(w,'Roll Back')
            snap(w,'rolled')
        edit(w)
        if route=='normal':final(w,'ready')
        else:w.settle()
        snap(w,'in',True)
        for x,y,axis in ([(788,527,650),(829,520,718)] if route=='normal' else [(619,512,650),(822,505,716),(786,512,650)]):
            mouse(w,x,y)
            u=snap(w,'try'+str(x))
            if 'Point 2' in u and ('Selected Point 2' in u or 'Point 2 at' in u):break
        else:raise AssertionError('point not picked')
        w.key('Escape')
        act(w,'Dimension')
        mouse(w,x,y)
        snap(w,'corner',True)
        mouse(w,axis,300)
        snap(w,'distance',True)
        s=save(w,'saved')
        say('DRIVER',label,route,s['constraints'][-1])
        assert s['constraints'][-1]['type']=='distance_to_line'
        act(w,'Finish Sketch')
        if route!='normal':act(w,'Roll Forward',False)
        pick(w,'Cut 2')
        snap(w,'built',True,wait(w.ui,lambda t:settled(t) and ('volume ' in t or 'failed' in t),'edited body'))
        edit(w)
        final(w,'reedit')
        save(w,'resaved')
        say('SAME',digest(w.path)==digest(w.run/'saved.solid'))
if __name__=='__main__':
    for label in sys.argv[1:]:
        for route in ('fast','normal','rolled','checked'):
            try:observe(label,route)
            except Exception:traceback.print_exc()
