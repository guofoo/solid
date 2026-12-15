from replay import *
def exercise(name,delay):
    with window('early-'+name.replace(' ','_')+str(delay),source=r/'windows/loss-trial-Undo-Line-Escape/disk.solid') as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        if name=='drag':
            act(w,'Pick')
            mouse(w,558,335,'down');mouse(w,590,319,'move')
        else:
            act(w,name)
            if name in ['Horizontal','Vertical','Coincident','Midpoint','Dimension']:mouse(w,558,335)
            if name in ['Equal','Parallel','Perpendicular','Tangent','Sketch Mirror','Sketch Row','Sketch Ring','Offset']:mouse(w,570,344)
        snap(w,'hand',True)
        say('UNDO',act(w,'Undo',False))
        u=snap(w,'history',True)
        def attempt():
            if name in ['Equal','Parallel','Perpendicular','Tangent','Midpoint']:mouse(w,606,350)
            elif name=='Sketch Mirror':mouse(w,650,302)
            elif name in ['Sketch Ring','Sketch Row','Offset']:w.key('ReturnKey')
            elif name in ['Sketch Fillet','Fix']: mouse(w,582,354)
            else:mouse(w,582,354)
        if name=='drag':
            mouse(w,590,319,'up')
        elif not delay:
            attempt()
            u=snap(w,'refused',True)
            say('REFUSED',name,checking in u)
        u=snap(w,'ready',True,wait(w.ui,lambda u:'Length 2 = 100 mm' in u and 'Checking support edges' not in u,'current reference'))
        if name!='drag':
            attempt()
            snap(w,'retried',True)
        w.key('Escape');act(w,'Finish Sketch')
        sk=save(w,'disk')
        say('WRITTEN',name,delay,len(sk['curves']),len(sk['constraints']),sk['constraints'][-1],sk['points'][8:])
        return digest(w.path)
for name in sys.argv[1:]:
    try:
        a=exercise(name,False)
        if name!='drag':say('MATCH',name, a==exercise(name,True))
    except Exception:traceback.print_exc()
