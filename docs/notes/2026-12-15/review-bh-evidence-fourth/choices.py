from fieldside import *
def choose(w):
    u=snap(w,'menu',True)
    say('MENU',[(n['name'],n['role'],n['bounds']) for n in w.full if 'adius' in n['name'] or 'iameter' in n['name']])
    if 'Radius' in rows(u):act(w,'Radius')
    else:
        node=next(n for n in w.full if n['name']=='Radius')
        x,y,a,b=node['bounds']
        mouse(w,int(x+a/2),int(y+b/2))
def probe(mode,build):
    with window('choice-'+mode+'-'+build,source=Path(os.environ['T'])/'windows/dia-guide2/result.solid',binary=r/'main/target/release' if build=='main' else None) as w:
        edit(w)
        act(w,'Diameter 1 = Ø75 mm')
        u=snap(w,'label')
        say('FIELDS',mode,[(n['name'],n['value'],n['states']) for n in w.full if 'Choose' in n['name'] or n['role']=='text_field'])
        if mode=='typed':w.write('75','80')
        if mode!='control':
            act(w,'Choose radius or diameter')
            if mode!='typed':choose(w)
            t=snap(w,'refused',True)
            say('DENIED',mode,state(t),status(t),checking in t)
        t=snap(w,'ready',True,w.settle() if build=='main' else opened(w))
        act(w,'Choose radius or diameter')
        if mode!='typed':choose(w)
        snap(w,'retry',True)
        w.key('Escape')
        sk=save(w,'disk')
        say('RESULT',mode,sk['constraints'][-1],digest(w.path))
for bld in sys.argv[1:]:
    for mode in ('early','control','typed'):
        try:probe(mode,bld)
        except Exception:traceback.print_exc()
