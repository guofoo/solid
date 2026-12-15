from fieldside import *
def known(w):return wait(w.ui,lambda t:settled(t) and 'Solving sketch' not in t and 'Checking support edges' not in t and (build=='main' or 'Pick a support edge or face' in t),'checked pose after sketch worker')
def finish(w,name):
    t=snap(w,'finished',True,known(w))
    act(w,"Save")
    t=wait(w.ui,lambda t:"Saved" in t and "Solving sketch" not in t and "Saving ..." not in t,"save after solving")
    snap(w,'disk',False,t)
    shutil.copyfile(w.path,w.run/'disk.solid')
    sk=json.loads(w.path.read_text())['items'][5]['sketch']
    act(w,'Finish Sketch');pick(w,'Extrude 3')
    u=wait(w.ui,lambda t:settled(t) and 'volume ' in t,'final Extrude 3')
    snap(w,'body',True,u)
    say('RESULT',name,sk['constraints'][-2],re.findall('volume [0-9.]+ mm3',u),digest(w.path))
def normal(seq,build,method):
    name='current-repeat-'+build+'-'+method+'-'+seq
    with window(name,'large',binary=r/'current/target/release' if build=='main' else None) as w:
        edit(w);known(w)
        key=driver(w,'12','16')
        w.rc('key','c=ReturnKey','wait=0')
        if seq=='wait':known(w)
        if method=='mouse':mouse(w,414,19,delay=0)
        elif method in ('type','omit'):act(w,'Undo')
        else:w.rc('key','c=KeyZ','logo=1','wait=0')
        t=snap(w,'undo')
        if seq=='wait':known(w)
        n=next((n for n in w.nodes() if n['id']==key),None)
        if n is None or n['value'] not in ('12','16'):
            say('NOFIELD',name,n)
            return
        old=w.readfield(key)
        say('REQUEST',name,state(t),status(t),old)
        if method=='mouse':
            node=next(n for n in w.nodes() if n['id']==key)
            x,y,d,h=node['bounds']
            mouse(w,int(x+d/2),int(y+h/2),delay=0)
            w.rc('key','c=KeyA','logo=1','wait=0')
            w.rc('key','t=14','wait=1')
        else:
            w.rc('ui','type','node='+key,'t=14','from=0','to='+str(len(old)))
        t=snap(w,'submitted')
        if w.readfield(key)!='14':
            t=known(w)
            if w.readfield(key)!='14':
                say('not applied',name,status(t));return
        if method!='omit':w.key('ReturnKey')
        t=snap(w,'first',True)
        say('HELD',name,state(t),checking in t,status(t))
        t=snap(w,'released',True,known(w))
        if 'Length 1 = 12 mm' in t:
            say('RETRY',name,w.readfield(key),status(t))
            snap(w,'before-retry')
            w.key('ReturnKey')
        finish(w,name)

for build in sys.argv[1:]:
    for method in ('omit','mouse'):
        for seq in ('now','now2','now3','wait'):
            try:normal(seq,build,method)
            except Exception:traceback.print_exc()
