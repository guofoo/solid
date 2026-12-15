from support import *
def extra(route):
    d=fixture('failed' if route=='failure' else 'no-edge' if route=='unlinked' else 'below')
    if route=='unlinked':d['items'][5].pop('pick_names')
    with window('extra-'+route,source=d) as w:
        u=tree(w,'initial')
        assert 'Sketch 3' in u
        if route=='unlinked':
            pick(w,'Cut 2');act(w,'Roll Back');edit(w)
            verify(w,route);return
        if route=='basic':
            pick(w,'Cut 1');act(w,'Roll Back');edit(w,'Sketch 2')
            tree(w,'before')
            act(w,'Point');mouse(w,500,302)
            tree(w,'edited')
            act(w,'Finish Sketch')
            store(w,'out')
            sk=json.loads(w.path.read_text())['items'][2]['sketch']
            say('BASIC',len(d['items'][2]['sketch']['points']),len(sk['points']),sk['points'][-1]);return
        if route=='failure':
            edit(w)
            snap(w,'done',True,wait(w.ui,lambda x:'Sketch 3 waits for Cut 1' in x and 'Length 2 = 45 mm' in x,'failed check'))
            act(w,'Dimension');mouse(w,619,526);snap(w,'corner')
            mouse(w,650,300)
            snap(w,'after',True)
            sk=store(w,'saved')
            say('FAILED-EDIT',sk['constraints'][-1]);return
        pick(w,'Cut 3')
        act(w,'Roll Back')
        edit(w)
        tree(w,'entry')
        for cmd in ['Roll Back','Roll Forward']:
            act(w,cmd,False);tree(w,cmd)
        u=opened(w)
        tree(w,'checked')
        act(w,'Finish Sketch')
        act(w,'Roll Forward')
        for i in range(3):
            edit(w)
            tree(w,'visit'+str(i))
            opened(w)
            act(w,'Point');mouse(w,500+i*32,301)
            snap(w,'attempt'+str(i))
            act(w,'Finish Sketch')
            sk=store(w,'save'+str(i))
            say('AGAIN',i,len(sk['points']),sk['points'][1])
for probe in ['unlinked','basic','failure','repeated']:
    try:extra(probe)
    except Exception:traceback.print_exc()
