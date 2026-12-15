from along import *
def run(build,mode,action):
    name='nonpress-'+build+'-'+mode+'-'+action
    with window(name,source=base('marked',0),binary=r/'main/target/release' if build=='main' else (r/'probe' if build=='probe' else None)) as w:
        def answer():return w.settle() if build=='main' else opened(w)
        w.settle();edit(w);answer()
        act(w,'Length 1 = 12 mm');w.change('12','16');w.key('Escape')
        timed(w,839,490,22)
        snap(w,'first')
        w.rc('key','c=KeyZ','logo=1','wait=1')
        if mode=='double':
            timed(w,839,490,22.1);snap(w,'pair')
            key=w.write('12','14')
        else:key=driver(w)
        t=snap(w,'typed')
        if action=='Return':w.key('ReturnKey')
        if action=='Save':w.rc('key','c=KeyS','logo=1','wait=1')
        if action=='tab':w.key('Tab')
        t=snap(w,'during')
        say('DENIED',name,state(t),checking in t,status(t))
        w.key('Escape')
        snap(w,'restored',False,answer())
        timed(w,839,490,22.3)
        t=snap(w,'last',True)
        focus=next((n for n in w.full if n['role']=='text_field' and 'focused' in n['states']),None)
        say('FOCUS',name,bool(focus),status(t))
        w.rc('key','t=18','wait=1')
        t=snap(w,'typed')
        if focus:assert w.readfield(focus['id'])=='18'
        w.key('ReturnKey')
        snap(w,'after',True)
        w.key('Escape');act(w,'Finish Sketch')
        sk=save(w,'disk')
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'body')
        snap(w,'body',True,u)
        say('RESULT',name,sk['constraints'][-2].get('value'),re.findall('volume [0-9.]+ mm3',u),digest(w.path))
        return w.path.read_bytes()

for build in sys.argv[1:]:
    for mode in ['row','double']:
        for action in ['ctrl','Return','Save','tab']:
            try:run(build,mode,action)
            except Exception:traceback.print_exc()
