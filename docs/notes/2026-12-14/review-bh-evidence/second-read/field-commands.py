from replay import *
def attempt(cmd,control):
    with window('text-'+cmd.replace(' ','_')+str(control),source=base('marked',0)) as w:
        edit(w)
        act(w,'Length 1 = 12 mm')
        m=re.search(r'#([0-9a-f]+) text_field ="12"',w.ui())
        assert m
        w.rc('ui','type','node='+m[1],'t=14','from=0','to=2')
        snap(w,'typed')
        if not control:
            act(w,cmd)
            u=snap(w,'refused',True)
            say('REFUSED',cmd,checking in u)
        snap(w,'ready',False,opened(w))
        act(w,cmd)
        snap(w,'retry',True)
        w.key('Escape')
        act(w,'Finish Sketch')
        sk=save(w,'saved')
        say('FIELD',cmd,control,[c for c in sk['constraints'] if c.get('id')==6],len(sk['curves']))
        return digest(w.path)
for cmd in ['Horizontal','Vertical','Coincident','Parallel','Perpendicular','Tangent','Equal','Fix','Dimension','Sketch Fillet','Midpoint','Sketch Ring','Sketch Row','Offset','Sketch Mirror','Convert','Replace Reference','Release Reference','Delete']:
    try:say('MATCH',cmd,attempt(cmd,False)==attempt(cmd,True))
    except Exception:traceback.print_exc()
