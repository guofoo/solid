from replay import *
original=r.parent/'windows/decisive-trial-fast/input.solid'
sentence='Roll forward to change Sketch 3: its support edges are checked when it is built'
def tree(w,label):
    u=snap(w,label,True)
    say('TREE',label,[v for v in rows(u) if v.startswith(('Sketch','Cut','Extrude'))])
    return u
def distance(w,label):
    final=wait(w.ui,lambda t:'Length 2 = 100 mm (reference)' in t or ('checking' not in t and 'Roll Forward to measure' in t),'100 or rolled row')
    snap(w,'ready-'+label,True,final)
    for x,y,axis in [(788,527,650),(829,520,718),(786,512,650),(619,512,650),(790,528,650)]:
        mouse(w,x,y)
        u=snap(w,'pt'+str(x))
        if 'Selected Point 2' in u or 'Point 2 at' in u:break
        w.key('Escape')
    else:raise AssertionError('no Point 2')
    w.key('Escape')
    act(w,'Dimension')
    mouse(w,x,y)
    snap(w,'chosen',True)
    mouse(w,axis,300)
    snap(w,'driver',True)
    sk=save(w,'driven')
    say('DRIVER',label,sk['constraints'][-1],sk['points'][1])
    act(w,'Finish Sketch')
    pick(w,'Cut 2')
    u=wait(w.ui,lambda t:settled(t) and ('volume ' in t or 'failed' in t),'Cut 2 result')
    snap(w,'built',True,u)
def runroll(route):
    source=original if route=='canonical' else r/'windows/rollback-canonical/before.solid'
    if route=='reopen':source=r/'windows/rollback-fast/refused.solid'
    with window('rollback-'+route,source=source) as w:
        if route=='canonical':
            save(w,'before')
            return
        if route=='reopen':
            tree(w,'reopened')
            edit(w)
            distance(w,route)
            return
        if route=='checked':
            edit(w)
            snap(w,'first',True,opened(w))
            act(w,'Finish Sketch')
        pick(w,'Cut 2' if route!='stock' else 'Cut 1')
        act(w,'Roll Back')
        tree(w,'rolled')
        edit(w)
        u=tree(w,'entry')
        say('OPEN MESSAGE',route,sentence in u)
        mouse(w,619,512)
        snap(w,'point',True)
        act(w,'Measure')
        mouse(w,619,512)
        snap(w,'measure',True)
        w.key('Escape')
        for cmd in ('Roll Forward','Roll Back'):
            act(w,cmd,False)
            tree(w,cmd)
        act(w,'Dimension')
        mouse(w,619,512)
        u=snap(w,'first-click',True)
        say('DENIED',route,sentence in u)
        mouse(w,650,300)
        snap(w,'second-click',True)
        act(w,'Fix')
        snap(w,'fix',True)
        sk=save(w,'refused')
        say('BYTES',route,digest(w.path)==digest(source),sk['constraints'][-1])
        act(w,'Finish Sketch')
        act(w,'Roll Forward',False)
        tree(w,'whole')
        edit(w)
        snap(w,'immediate',True)
        distance(w,route)
if __name__=='__main__':
    for route in sys.argv[1:]:
        try:runroll(route)
        except Exception:traceback.print_exc()
