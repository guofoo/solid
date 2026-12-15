from fieldside import *
def case(n,m,kind):
    name=f'proof-{runid}-{kind}-{n}-{m}'
    with window(name,source=base('marked',0)) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        if kind=='dimension':act(w,'Dimension')
        act(w,'Undo')
        if kind=='field':driver(w)
        for i in range(n):
            mouse(w,800,490,delay=0)
            say('REFUSED',name,i,checking in snap(w,'early'+str(i)))
        snap(w,'ready',False,opened(w))
        for i in range(m):
            mouse(w,800,490,delay=0)
            u=snap(w,'click'+str(i))
            say('FOCUS',name,i,'focusable,focused' in u,status(u))
        snap(w,'last',True)
        if 'focusable,focused' in u and re.search(r'text_field ="(12|14)" focusable,focused',u):
            w.write(re.search(r'text_field ="(12|14)" focusable,focused',u)[1],'18')
            w.key('ReturnKey')
            snap(w,'after',True)
        w.key('Escape')
        act(w,'Finish Sketch')
        sk=save(w,'disk')
        pick(w,'Extrude 3')
        body=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'final Extrude 3')
        snap(w,'body',True,body)
        say('VOLUME',name,re.findall('volume [0-9.]+ mm3',body))
        say('LABEL',name,digest(w.path),sk['constraints'][-2])
for runid,kind in enumerate(sys.argv[1:]):
    for n in (2,):
        for m in (2,):
            try:case(n,m,kind)
            except Exception:traceback.print_exc()
