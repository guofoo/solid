from replay import *
p=(440,210)
q=(473,232)
end=(537,220)
def attempt(w,hand):
    if hand=='Dimension':
        mouse(w,650,311)
    elif hand=='Trim':mouse(w,507,526)
    elif hand=='Pick':act(w,'Delete')
    elif hand=='Selection':act(w,'Fix')
    elif hand=='Typed':w.key('ReturnKey')
    elif hand=='Drag':
        mouse(w,791,528,'down')
        mouse(w,809,540,'move')
        mouse(w,820,546,'up')
    elif hand in ('Slot2','Arc2','JoinedArc','SizeClick'):mouse(w,*end)
    else:mouse(w,*q)
def probe(hand,control):
    name='tools-'+hand.replace(' ','_')+('-control' if control else '')
    with window(name,source=base('marked',0)) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm')
        w.change('12','14')
        w.key('Escape')
        act(w,{'Arc2':'Arc','Slot2':'Slot','JoinedArc':'Line','Typed':'Line','SizeClick':'Line','Selection':'Pick','Drag':'Pick'}.get(hand,hand))
        if hand in ('Dimension','Pick','Selection'): mouse(w,791,522)
        if hand=='Selection': w.rc('mouse','k=click','x=790','y=434','shift=1','wait=1')
        if hand not in ('Dimension','Pick','Selection','Trim','Drag'):mouse(w,*p)
        if hand in ('Slot2','Arc2','JoinedArc','Typed','SizeClick'):mouse(w,*q)
        if hand=='JoinedArc':w.key('KeyA')
        snap(w,'draft',True)
        act(w,'Undo')
        if hand in ('Typed','SizeClick'):
            mouse(w,*end,'move')
            m=re.search(r'#([0-9a-f]+) text_field [^\n]*,49',w.ui())
            assert m
            w.rc('ui','type','node='+m[1],'t=19','from=0','to=0')
        snap(w,'undo')
        if not control:
            attempt(w,hand)
            u=snap(w,'refused',True)
            say('REFUSED',hand,checking in u)
        snap(w,'ready',True,opened(w))
        attempt(w,hand)
        snap(w,'retry',True)
        if hand=='Arc': mouse(w,*end)
        if hand=='Slot':mouse(w,*end)
        if hand in ['Path','Arc','Arc2']:w.key('ReturnKey')
        if hand in ['Line','Centreline','Typed','SizeClick','JoinedArc']:w.key('Escape')
        if 'Finish Sketch' in w.ui():act(w,'Finish Sketch')
        u=snap(w,'left')
        sk=save(w,'disk')
        say('TOOL',name,digest(w.path),len(sk['curves']),len(sk['points']),len(sk['constraints']))
if __name__=='__main__':
    for item in sys.argv[1:]:
        for control in (False, True):
            try:probe(item,control)
            except Exception:traceback.print_exc()
        a=r/'windows'/('tools-'+item.replace(' ','_'))
        c=Path(str(a)+'-control')
        if (a/'disk.solid').exists() and (c/'disk.solid').exists():say('MATCH',item,digest(a/'disk.solid')==digest(c/'disk.solid'))
