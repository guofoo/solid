from fieldside import *
def test(dirty,n):
    name='request-'+dirty+'-'+str(n)
    with window(name,source=base('marked',0)) as w:
        edit(w)
        if dirty=='unsaved':
            opened(w)
            act(w,'Length 1 = 12 mm');w.change('12','16')
            act(w,'Undo');opened(w);act(w,'Redo')
            k=driver(w,'16')
        else:k=driver(w)
        t=snap(w,'typed')
        assert '"14" focusable,focused' in t
        for i in range(n):
            assert state(t)=='checking'
            say('request',w.rc('close'))
            t=snap(w,'refused'+str(i))
            say('DENIED',name,i,checking in t, 'Save changes before closing?' not in t,'"14" focusable,focused' in t,w.path.read_bytes()==(w.run/'input.solid').read_bytes())
            assert checking in t and 'Save changes before closing?' not in t and '"14" focusable,focused' in t
        t=snap(w,'open',True,opened(w))
        assert '"14" focusable,focused' in t and w.readfield(k)=='14'
        say('request after',w.rc('close'))
        t=snap(w,'dialog',True)
        assert 'Save changes before closing?' in t
        act(w,'Cancel')
        snap(w,'cancelled',True)
        sk=save(w,'disk')
        act(w,'Finish Sketch');pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'Extrude 3 volume')
        snap(w,'body',True,u)
        say('RESULT',name,sk['constraints'][-2]['value'],re.findall('volume [0-9.]+ mm3',u),digest(w.path))
for kind in sys.argv[1:]:
    for n in (2,1,0):test(kind,n)
