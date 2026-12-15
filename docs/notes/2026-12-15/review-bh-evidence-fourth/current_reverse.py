from along import *
def bridge(who,mode,repetition,clock,history='Undo',edge=839):
    name='current-checked-reverse-'+who+'-'+mode+'-'+str(repetition)+'-'+clock+'-'+history+'-'+str(edge)
    with window(name,source=base('marked',0),binary=r/'current'/'target/release' if who=='main' else (r/'probe' if who=='probe' else None)) as w:
        w.settle();edit(w)
        if who=='main':opened(w)
        else:opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        if history=='Redo':
            act(w,'Undo')
            if who=='main':opened(w)
            else:opened(w)
        act(w,'Dimension')
        def hit(x,y,t):
            if clock=='remote':mouse(w,x,y)
            else:timed(w,x,y,t)
        snap(w,'pre',True);hit(edge,490,50)
        snap(w,'first')
        w.rc('key','c=KeyZ','logo=1','shift='+str(int(history=='Redo')),'wait=1')
        if mode=='far':hit(490,221,50.1)
        if mode=='near':hit(839,490,50.1)
        if mode=='otherlabel':hit(650,578,50.1)
        if mode=='miss':hit(edge+17,490,50.1)
        t=snap(w,'pending')
        say('DURING',name,state(t),checking in t,status(t))
        if who=='main':opened(w)
        else:opened(w)
        hit(edge,490,50.2)
        t=snap(w,'end',True)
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
def safely(*args):
    try:return bridge(*args)
    except Exception:traceback.print_exc()
if __name__=='__main__':
    for who in sys.argv[1:]:
        for clock in ['event']:
            for i in range(3 if who=='trial' else 1):
                ans=safely(who,'control',i,clock)
                for mode in ['far','miss','near'] if i==0 else ['far']:
                    val=safely(who,mode,i,clock)
                    say('EQUAL',who,clock,i,mode,ans==val and ans is not None)
        for hist in ['Redo']:
            for mode in ('control','far'):safely(who,mode,0,'event',hist)
