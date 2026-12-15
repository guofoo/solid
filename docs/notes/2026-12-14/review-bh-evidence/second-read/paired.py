from replay import *
def pair(cmd,delay):
    with window('pair-'+cmd.replace(' ','_')+str(delay),source=r/'windows/loss-trial-Undo-Line-Escape/disk.solid') as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        ordinary=cmd.startswith('multi-')
        if not ordinary:act(w,cmd)
        act(w,'Undo')
        if ordinary:
            mouse(w,570,344)
            w.rc('mouse','k=click','x=606','y=350','shift=1','wait=1')
        elif cmd in ('Midpoint','Tangent'):
            mouse(w,558,335)
            if cmd=='Tangent':mouse(w,570,344)
        elif cmd!='Sketch Fillet':
            mouse(w,570,344)
            if cmd=='Sketch Ring': mouse(w,650,491)
            if cmd=='Offset':
                m=re.search(r'#([0-9a-f]+) text_field [^\n]*,49',w.ui())
                if m:w.rc('ui','type','node='+m[1],'t=3','from=0','to=0')
        snap(w,'first',True)
        def attempt():
            if ordinary:act(w,cmd[6:])
            elif cmd=='Sketch Mirror':mouse(w,650,300)
            elif cmd=='Sketch Fillet':mouse(w,582,354)
            elif cmd in ['Midpoint','Tangent']:mouse(w,606,350)
            else:w.key('ReturnKey')
        if not delay:
            attempt()
            u=snap(w,'refused',True)
            say('REFUSED',cmd,checking in u)
        snap(w,'ready',True,opened(w))
        attempt()
        snap(w,'retried',True)
        w.key('Escape');act(w,'Finish Sketch')
        sk=save(w,'disk')
        say('WRITTEN',cmd,delay,len(sk['curves']),len(sk['constraints']),sk['constraints'][-1])
        return digest(w.path)
for action in sys.argv[1:]:
    try:say('MATCH',action,pair(action,False)==pair(action,True))
    except Exception:traceback.print_exc()
