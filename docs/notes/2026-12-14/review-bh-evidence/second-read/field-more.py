from replay import *
def runfield(part,way):
    name='retest-'+part+'-'+way
    with window(name,part) as w:
        edit(w)
        if way=='late':opened(w)
        act(w,'Length 1 = 12 mm')
        m=re.search(r'#([0-9a-f]+) text_field ="12"',w.ui())
        assert m
        say(w.rc('ui','type','node='+m[1],'t=14','from=0','to=2'))
        snap(w,'typed')
        if way=='redo':w.key('ReturnKey')
        if way=='other':act(w,'Fix')
        if way=='delete':act(w,'Delete')
        if way=='keypad':w.key('NumpadEnter')
        if way.startswith('cmd-'):act(w,way[4:])
        snap(w,'input',True)
        snap(w,'opened',True,opened(w))
        w.key('NumpadEnter' if way=='keypad' else 'ReturnKey')
        snap(w,'retry',True)
        wait(w.ui,lambda u:'Solving sketch' not in u,'dimension solve')
        sk=save(w,'saved')
        say('FIELD',name,[c.get('value') for c in sk['constraints'] if c.get('id')==6],digest(w.path))
        act(w,'Finish Sketch')
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and 'volume ' in t,'body')
        say('VOL',name,re.findall(r'volume .*? mm3',u))

for part,ways in [('large',['wait','late']),('marked',['cmd-'+cmd for cmd in ['Horizontal','Vertical','Coincident','Parallel','Perpendicular','Tangent','Equal','Fix','Dimension','Sketch Fillet','Midpoint','Sketch Ring','Sketch Row','Offset','Sketch Mirror','Convert','Replace Reference','Release Reference','Delete']])]:
    for way in ways:
        try:runfield(part,way)
        except Exception:traceback.print_exc()
