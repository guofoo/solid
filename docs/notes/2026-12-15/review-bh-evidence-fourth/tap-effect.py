from replay import *
def triangle(bld,hist,num,accepted,attempt):
    name='triangle-'+bld+'-'+hist+'-'+str(num)+'-'+str(accepted)+'-'+str(attempt)
    with window(name,source=base('marked',0),binary=r/'diagnostic' if bld=='probe' else None) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','14');w.key('Escape')
        if hist=='Redo':act(w,'Undo');opened(w)
        act(w,'Line')
        mouse(w,440,210);mouse(w,473,232)
        act(w,hist)
        for j in range(num):
            mouse(w,537,220)
            u=snap(w,'reject'+str(j))
            say('DENIED',name,j,checking in u)
        snap(w,'answer',False,opened(w))
        for j in range(accepted):
            mouse(w,537,220)
            u=snap(w,'retry'+str(j))
            say('SAYS',name,j,status(u))
        snap(w,'before-next',True)
        mouse(w,440,210)
        snap(w,'next',True)
        w.key('Escape');act(w,'Finish Sketch')
        sk=save(w,'disk')
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'final body')
        snap(w,'body',True,u)
        say('GEOMETRY',name,len(sk['curves']),len(sk['outlines']),re.findall('volume [0-9.]+ mm3',u),digest(w.path))
for build in sys.argv[1:]:
    for hist in ['Undo','Redo']:
        for num,accepted,i in [(0,2,0),(1,2,0),(2,2,0),(2,2,1),(0,3,0),(2,3,0)]:
            try:triangle(build,hist,num,accepted,i)
            except Exception:traceback.print_exc()
