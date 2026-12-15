from fieldside import *
def timed(w,x,y,t):
    a=w.rc('mouse','k=click','x='+str(x),'y='+str(y),'time='+str(t),'wait=1')
    assert 'ok' in a,a
def effect(w,name):
    u=snap(w,'end',True)
    focused=any(n['role']=='text_field' and n['value'] in ['12','14'] and 'focused' in n['states'] for n in w.full)
    if focused:
        old=next(n['value'] for n in w.full if n['role']=='text_field' and 'focused' in n['states'])
        w.change(old,'18')
    w.key('Escape');act(w,'Finish Sketch')
    sk=save(w,'disk')
    pick(w,'Extrude 3')
    u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'body')
    snap(w,'body',True,u)
    say('RESULT',name,focused,sk['constraints'][-2].get('value'),len(sk['curves']),re.findall('volume [0-9.]+ mm3',u),digest(w.path))
    return w.path.read_bytes()
def label(mode,build,variant=''):
    name='cross-'+build+'-'+mode+variant
    with window(name,source=base('marked',0),binary=r/'main'/ 'target/release' if build=='main' else None) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        act(w,'Dimension')
        timed(w,800,490,50)
        snap(w,'first')
        if 'key' in mode:w.rc('key','c=KeyZ','logo=1','wait=1')
        else:act(w,'Undo')
        t=snap(w,'pending')
        if mode.startswith('far'):timed(w,490,221,50.1)
        if mode.startswith('near'):timed(w,800,490,50.1)
        if mode.startswith('axis'):timed(w,650,578,50.1)
        if mode.startswith('button'):timed(w,414,19,50.1)
        u=snap(w,'refusal')
        say('TEST',name,state(t),checking in u,status(u))
        snap(w,'open',False,opened(w))
        timed(w,800,490,50.2)
        return effect(w,name)
if __name__=='__main__':
    for bld in sys.argv[1:]:
        for key in ('','key'):
            for mode in ['control','far','axis','near']:
                try:label(mode+key,bld)
                except Exception:traceback.print_exc()
