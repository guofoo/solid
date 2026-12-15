from along import *
def one(mode,input,bld):
    name='over-'+mode+'-'+input+'-'+bld
    with window(name,source=base('marked',0),binary=r/'probe' if bld=='probe' else None) as w:
        w.settle();edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','16');w.key('Escape')
        if mode=='Line':
            act(w,'Line')
            timed(w,440,210,20);timed(w,473,232,21)
            target=(537,220)
        else:
            target=(839,490)
        timed(w,*target,22)
        snap(w,'first')
        w.rc('key','c=KeyZ','logo=1','wait=1')
        k=driver(w)
        t=snap(w,'typed')
        if input=='Return':w.key('ReturnKey')
        if input=='Save':w.rc('key','c=KeyS','logo=1','wait=1')
        if input=='tab':w.key('Tab')
        t=snap(w,'during')
        say('DENIED',name,state(t),checking in t)
        w.key('Escape')
        snap(w,'restored',False,opened(w))
        timed(w,*target,22.3)
        t=snap(w,'last',True)
        say('ANSWER',name,status(t))
        if mode=='Line':timed(w,440,210,23)
        effect(w,name)
for bld in sys.argv[1:]:
    for mode in ['Line','Pick']:
        for action in ['ctrl','Return','Save','tab']:
            try:one(mode,action,bld)
            except Exception:traceback.print_exc()
