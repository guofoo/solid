from along import *
def run(build,mode,action):
    name='quick-'+build+'-'+mode+'-'+action
    with window(name,source=base('marked',0),binary=r/'main/target/release' if build=='main' else (r/'probe' if build=='probe' else None)) as w:
        def answer():return w.settle() if build=='main' else opened(w)
        w.settle();edit(w);answer()
        act(w,'Length 1 = 12 mm');w.change('12','16');w.key('Escape')

        w.rc('key','c=KeyZ','logo=1','wait=1')
        if mode.startswith('double'):
            mouse(w,839,490);mouse(w,839,490)
            key=w.write('12','14')
        else:key=driver(w)

        if action=='Return':w.key('ReturnKey')
        if action=='Save':w.rc('key','c=KeyS','logo=1','wait=1')
        if action=='tab':w.key('Tab')
        t=snap(w,'during')
        say('DENIED',name,state(t),checking in t,status(t))
        w.key('Escape')
        snap(w,'restored',False,answer())
        mouse(w,839,490)
        t=snap(w,'last',True)
        focus=next((n for n in w.full if n['role']=='text_field' and 'focused' in n['states']),None)
        say('FOCUS',name,bool(focus),status(t))
        w.rc('key','t=18','wait=1')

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
    for mode in ['double1','double2','double3']:
        for action in ['ctrl','Return']:
            try:run(build,mode,action)
            except Exception:traceback.print_exc()
