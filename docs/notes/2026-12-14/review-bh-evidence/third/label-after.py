from fieldside import *
def case(n,m,kind):
    name=f'label-{kind}-{n}-{m}'
    with window(name,source=base('marked',0)) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        if kind=='dimension':act(w,'Dimension')
        act(w,'Undo')
        if kind=='field':driver(w)
        for i in range(n):
            mouse(w,800,490)
            say('REFUSED',name,i,checking in snap(w,'early'+str(i)))
        snap(w,'ready',False,opened(w))
        for i in range(m):
            mouse(w,800,490)
            u=snap(w,'click'+str(i))
            say('FOCUS',name,i,'focusable,focused' in u,status(u))
        snap(w,'last',True)
        if 'focusable,focused' in u and re.search(r'text_field ="(12|14)" focusable,focused',u):
            w.rc('key','t=18','wait=1')
            w.key('ReturnKey')
            snap(w,'after',True)
        w.key('Escape')
        act(w,'Finish Sketch')
        sk=save(w,'disk')
        say('LABEL',name,digest(w.path),sk['constraints'][-2])
for kind in sys.argv[1:]:
    for n in (0,1,2):
        for m in (1,2,3):
            try:case(n,m,kind)
            except Exception:traceback.print_exc()
