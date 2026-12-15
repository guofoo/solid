from support import *
for mode in ('other','hover','undone','hide','ready-roll','after-rollback'):
    data=fixture('below' if mode=='after-rollback' else 'stock')
    if mode in ('other','hide'):data=json.loads(base('marked',0).read_text())
    if mode=='hide':data['items'][4]['visible']=False
    with window('notice2-'+mode,source=data) as w:
        if mode=='undone':
            edit(w);opened(w)
            act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
            act(w,'Undo')
            snap(w,'history',True)
            act(w,'Measure')
            mouse(w,618,527)
            snap(w,'measure',True)
            snap(w,'done',True,opened(w))
            continue
        if mode=='ready-roll':
            edit(w);opened(w);act(w,'Finish Sketch')
        if mode!='hide':
            pick(w, 'Cut 1' if mode=='other' else 'Cut 3' if mode=='after-rollback' else 'Cut 2')
            act(w,'Roll Back')
            tree(w,'before')
        edit(w)
        tree(w,'entry')
        if mode in ('hover','ready-roll'):
            mouse(w,490,512);snap(w,'line',True)
            act(w,'Line')
            mouse(w,509,512,'move')
            snap(w,'hover',True)
            mouse(w,509,512)
            snap(w,'attempt',True)
            act(w,'Finish Sketch')
            act(w,'Roll Forward')
            edit(w)
            tree(w,'immediate')
            snap(w,'checked',True,opened(w))
        else:
            snap(w,'done',True,wait(w.ui,lambda t:'Length 2 = updating' not in t and 'Checking support edges' not in t,'completed check'))
            act(w,'Point');mouse(w,499,304)
            snap(w,'attempt',True)
            sk=store(w,'saved')
            say('POINT',mode,len(sk['points']),sk['points'][1],sk['constraints'][-1])
