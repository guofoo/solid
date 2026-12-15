from replay import *
def exercise(name,delay):
    with window('before-'+name+str(delay),source=base('marked',0)) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        if name=='drag':
            mouse(w,791,522,'down');mouse(w,830,506,'move')
        elif name=='dimension':
            act(w,'Dimension');mouse(w,791,522)
        elif name=='replace':
            mouse(w,738,615);act(w,'Replace Reference')
        elif name=='convert':
            act(w,'Convert')
        elif name=='horizontal':
            act(w,'Horizontal');mouse(w,791,522)
        snap(w,'hand',True)
        say('UNDO',act(w,'Undo',False))
        u=snap(w,'history',True)
        def attempt():
            if name=='dimension':mouse(w,650,300)
            elif name=='horizontal':mouse(w,490,528)
            else:mouse(w,740,614)
        if name=='drag':
            mouse(w,836,503,'up')
        elif not delay:
            attempt()
            snap(w,'refused',True)
        u=snap(w,'ready',True,wait(w.ui,lambda u:'Length 2 = 100 mm' in u and 'checking' not in u and 'Checking support edges' not in u,'current reference'))
        if name!='drag':
            attempt()
            snap(w,'retried',True)
        w.key('Escape');act(w,'Finish Sketch')
        sk=save(w,'disk')
        say('WRITTEN',name,delay,sk['constraints'][-1],sk['points'][1])
for name in sys.argv[1:]:
    for delay in ([False] if name=='drag' else [False,True]):
        try:exercise(name,delay)
        except Exception:traceback.print_exc()
