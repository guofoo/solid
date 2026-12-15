from fieldside import *
def known(w):return wait(w.ui,lambda t:settled(t) and 'Solving sketch' not in t and 'Pick a support edge or face' in t,'checked pose after sketch worker')
def finish(w,name):
    t=snap(w,'finished',True,known(w))
    sk=save(w,'disk')
    act(w,'Finish Sketch');pick(w,'Extrude 3')
    u=wait(w.ui,lambda t:settled(t) and 'volume ' in t,'final Extrude 3')
    snap(w,'body',True,u)
    say('RESULT',name,sk['constraints'][-2],re.findall('volume [0-9.]+ mm3',u),digest(w.path))
def normal(seq):
    name='ordinary-'+seq
    with window(name,'large') as w:
        edit(w);opened(w)
        key=driver(w,'12','16')
        w.rc('key','c=ReturnKey','wait=0')
        if seq=='wait':known(w)
        act(w,'Undo')
        t=snap(w,'undo')
        if seq=='wait':known(w)
        n=next((n for n in w.nodes() if n['id']==key),None)
        if n is None or n['value'] not in ('12','16'):
            say('NOFIELD',name,n)
            return
        old=w.readfield(key)
        say('REQUEST',name,state(t),status(t),old)
        w.rc('ui','type','node='+key,'t=14','from=0','to='+str(len(old)))
        t=snap(w,'submitted')
        if w.readfield(key)!='14':
            t=known(w)
            if w.readfield(key)!='14':
                say('not applied',name,status(t));return
        w.key('ReturnKey')
        t=snap(w,'first',True)
        say('HELD',name,state(t),checking in t,status(t))
        t=snap(w,'released',True,known(w))
        if '"14" focusable,focused' in t and 'Length 1 = 12 mm' in t:
            assert w.readfield(key)=='14'
            w.key('ReturnKey')
        finish(w,name)
def reproduce(binary,ctrl,part):
    name='held-'+binary+'-'+part+'-'+str(ctrl)
    if ctrl:os.environ.pop('BH_QUEUE',None)
    else:os.environ['BH_QUEUE']='1'
    with window(name,part,source=base('marked',0) if part=='marked' else None,binary=r/binary) as w:
        edit(w);opened(w)
        k=driver(w,'12','16');w.key('ReturnKey');known(w)
        if ctrl:
            act(w,'Undo')
            known(w)
        k=w.write('12' if ctrl else '16','14')
        snap(w,'typed')
        w.key('ReturnKey')
        t=snap(w,'delivered',True)
        say('DELIVERY',name,status(t),state(t),'focus14','"14" focusable,focused' in t,'unchanged',w.path.read_bytes()==(w.run/'input.solid').read_bytes())
        t=snap(w,'answer',True,known(w))
        if not ctrl:
            say('BEFORE RETRY',name,w.readfield(k),status(t))
            w.key('ReturnKey')
        finish(w,name)
for item in sys.argv[1:]:
    if item=='trial':
        for seq in ('now','now2','wait'):
            try:normal(seq)
            except Exception:traceback.print_exc()
    else:
        for part in ('marked','large'):
            for ctrl in (False,True):
                try:reproduce(item,ctrl,part)
                except Exception:traceback.print_exc()
