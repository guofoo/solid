from replay import *
def trial(action,late):
    name='aim-'+action+('-wait' if late else '')
    with window(name,source=r/'windows/loss-trial-Undo-Line-Escape/disk.solid') as w:
        edit(w)
        opened(w)
        act(w,'Length 1 = 12 mm')
        w.change('12','14')
        w.key('Escape')
        act(w,action)
        snap(w,'active')
        act(w,'Undo')
        snap(w,'undo')
        first=(558,335)
        if action in ['Horizontal','Vertical','Coincident','Dimension','Tangent','Sketch Ring']:
            mouse(w,*first)
            snap(w,'first',True)
            spot=(582,354)
        elif action in ['Parallel','Perpendicular','Equal','Sketch Mirror']:
            mouse(w,570,344)
            snap(w,'first',True)
            spot=(606,350)
        elif action=='Fix':spot=first
        else:spot=(570,344)
        if not late:
            mouse(w,*spot)
            u=snap(w,'refused',True)
            say('DID_REFUSE',name,checking in u)
        snap(w,'ready',True,opened(w))
        mouse(w,*spot)
        snap(w,'retry',True)
        sk=save(w,'outcome')
        say('END',name,digest(w.path),len(sk['curves']),len(sk['constraints']),sk['constraints'][-1])
for action in sys.argv[1:]:
    for late in [False,True]:
        try:trial(action,late)
        except Exception:traceback.print_exc()
