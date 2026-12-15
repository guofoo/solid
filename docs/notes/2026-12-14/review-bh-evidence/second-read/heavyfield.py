from replay import *
def runlarge(build,mode):
    label='heavyfield-'+build+'-'+mode
    with window(label,'large',tag=build=='tag',binary=r/'mutants'/build if build not in ('trial','tag') else None) as w:
        edit(w)
        if mode=='late':opened(w)
        act(w,'Length 1 = 12 mm')
        snap(w,'before')
        if mode=='blur':
            m=re.search(r'#([0-9a-f]+) text_field ="12"',w.ui())
            say(w.rc('ui','type','node='+m[1],'t=14','from=0','to=2'))
            mouse(w,610,527)
        else:w.change('12','14')
        snap(w,'submitted',True)
        if mode=='save':
            act(w,'Save')
        u=wait(w.ui,lambda t:checking in t or 'Length 1 = 14 mm' in t or 'Saved ' in t or 'Pick a support edge or face' in t,'field answer')
        snap(w,'receipt',False,u)
        snap(w,'done',True,opened(w))
        s=save(w,'disk')
        say('RESULT',label,s['points'][1],s['constraints'][-2:],digest(w.path))
        act(w,'Finish Sketch')
        pick(w,'Extrude 3')
        snap(w,'volume',False,wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'final volume'))
if __name__=='__main__':
    for build in sys.argv[1:]:
        for mode in ('early','late','blur'):
            try:runlarge(build,mode)
            except Exception:traceback.print_exc()
