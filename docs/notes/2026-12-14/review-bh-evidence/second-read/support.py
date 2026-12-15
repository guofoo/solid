from replay import *
original=r/'windows/rollback-canonical/before.solid'
def fixture(route):
    d=json.loads(original.read_text())
    rows=d['items']
    if route in ('failed','failed-rolled'):
        rows[4]['combine']['mode']='intersect'
        rows[3]['position'][0]=300.
    if route=='suppressed':rows[4]['suppressed']=True
    if route=='endoff':rows[7]['suppressed']=True
    if route=='no-edge':
        rows[5]['sketch'].pop('part_curves')
    if route in ['later','below','above','swapped','above-suppressed']:
        block=dict(id=9,name='Box 1',position=[33.,10.,10.],rotation=[0.,0.,0.],color=[146,140,130],visible=True,shape=dict(type='box',width=3.,height=3.,depth=30.))
        new=copy.deepcopy(rows[7])
        new.update(id=10,name='Cut 3',combine=dict(mode='cut',inputs=[8,9]))
        d['next_id']=11
        if route in ('above','above-suppressed','swapped'):
            if route=='swapped':
                new['combine']['inputs'][0]=2
                rows[4]['combine']['inputs'][0]=10
                rows[2:2]=[block,new]
            else:
                new['combine']['inputs'][0]=5
                rows[7]['combine']['inputs'][0]=10
                rows[5:5]=[block,new]
            if route=='above-suppressed':new['suppressed']=True
        else:rows.extend([block,new])
    return d
def tree(w,label):
    u=snap(w,label,True)
    say('TREE',label,[v for v in rows(u) if v.startswith(('Sketch ','Cut ','Extrude ','Box ')) and v[-1] not in 'etp'])
    return u
def store(w,label):
    act(w,'Save')
    u=wait(w.ui,lambda t:'Saved ' in t,'named Save')
    shutil.copyfile(w.path,w.run/(label+'.solid'))
    return next(i['sketch'] for i in json.loads(w.path.read_bytes())['items'] if i['name']=='Sketch 3')
def verify(w,route):
    snap(w,'entry',True)
    u=wait(w.ui,lambda t:('Checking support edges' not in t and 'Length 2 = updating' not in t and '3D view' in t) or 'Roll forward to change Sketch 3' in t,'support result')
    tree(w,'final')
    act(w,'Point')
    mouse(w,499,304)
    snap(w,'point-edit',True)
    w.key('Escape')
    w.key('Escape')
    sk=store(w,'attempt')
    say('POINT',route,len(sk['points']),sk['points'][1],sk['constraints'][-1])
    act(w,'Finish Sketch')
    if 'button "Roll Forward"' in w.ui():act(w,'Roll Forward')
    pick(w,'Cut 2')
    u=w.settle()
    snap(w,'body',True,u)
def examine(route):
    with window('support-'+route,source=fixture(route)) as w:
        u=tree(w,'initial')
        if 'Sketch 3' not in u:
            u=w.settle()
            if 'Sketch 3' not in u:snap(w,'invalid',True,u);return
        if route in ('undo','redo','width-undo','back-undo'):
            edit(w);opened(w)
            act(w,'Length 1 = 12 mm')
            w.change('12','14')
            act(w,'Finish Sketch')
            if route=='redo':act(w,'Undo')
        if route in ('failed-rolled',):
            edit(w)
            snap(w,'prechecked',True,wait(w.ui,lambda t:'Length 2 = updating' not in t and 'Checking support edges' not in t,'failure'))
            act(w,'Finish Sketch')
        if route in ('later','below','undo','redo','no-edge','failed-rolled','back-undo'):
            pick(w,'Cut 3' if route in ('below','later') else 'Cut 2')
            act(w,'Roll Back')
            tree(w,'rolled')
            if route in ('undo','redo'):
                act(w,route.capitalize())
                tree(w,'history')
            if route=='back-undo':
                edit(w)
                act(w,'Undo')
                snap(w,'history',True)
                act(w,'Finish Sketch')
                act(w,'Roll Forward')
            if route=='later':act(w,'Roll Forward')
        edit(w)
        verify(w,route)
for route in sys.argv[1:]:
    try:examine(route)
    except Exception:traceback.print_exc()
