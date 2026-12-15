from replay import *
def hold(action,attempt,tag):
    name='stored-'+action+'-'+attempt+('-tag' if tag else '')
    with window(name,source=r/'windows/loss-trial-Undo-Line-Escape/disk.solid',tag=tag) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm')
        w.change('12','14')
        w.key('Escape')
        act(w,action)
        act(w,'Undo')
        snap(w,'checking')
        pts=[(558,335),(582,354),(629,346)]
        if action=='Horizontal':
            pts=[(570,345),(607,350)]
        if attempt!='control':
            mouse(w,*pts[0])
            snap(w,'refused',True)
        snap(w,'arrived',True,opened(w))
        if attempt=='return':w.key('ReturnKey')
        elif attempt!='nothing':mouse(w,*pts[1])
        snap(w,'next',True)
        sk=save(w,'outcome')
        say('RESULT',name,sk['constraints'][7:],sk['points'][8:])
for cmd in ['Fix','Horizontal']:
    for way in ['different','control','return','nothing']:
        try:hold(cmd,way,False)
        except Exception:traceback.print_exc()
