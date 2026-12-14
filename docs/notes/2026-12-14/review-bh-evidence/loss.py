from replay import *
def probe(build,history,tool,key,late):
    label='loss-'+build+'-'+history+'-'+tool+'-'+key+('-wait' if late else '')
    with window(label,source=base('marked',0),tag=build=='tag',binary=r/'base/target/release' if build=='base' else None) as w:
        edit(w)
        opened(w)
        act(w,'Length 1 = 12 mm')
        w.change('12','14')
        if history=='Redo':
            act(w,'Undo')
            opened(w)
        act(w,tool)
        for x,y in [(440,210),(473,232),(537,220)]:mouse(w,x,y)
        snap(w,'draft',True)
        act(w,history)
        u=snap(w,'pending',True)
        if late:opened(w)
        if key=='click':mouse(w,440,210)
        else:w.key(key)
        u=snap(w,'key',True)
        refused=checking in u
        snap(w,'arrived',True,opened(w))
        if refused:
            if key=='click':mouse(w,440,210)
            else:w.key(key)
            snap(w,'retry',True)
        act(w,'Finish Sketch')
        s=save(w,'disk')
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'final volume')
        snap(w,'result',True,u)
        say('READ',label,refused,len(s['curves']),len(s['outlines']),[p['at'] for p in s['points'][8:]],re.findall('volume [0-9.]+ mm3',u))
if __name__=='__main__':
    for bld in sys.argv[1:]:
        for history in ('Undo','Redo'):
            for tool,key in [('Line','Escape'),('Line','ReturnKey'),('Path','ReturnKey'),('Line','click')]:
                for late in [False,True] if bld=='trial' else [False]:
                    try:probe(bld,history,tool,key,late)
                    except Exception:traceback.print_exc()
