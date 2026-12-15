from replay import *
for name in ('pending','rolled','early-point','ready-point'):
    with window('cue-'+name,source=base('marked',0) if name!='rolled' else r/'windows/rollback-canonical/before.solid') as w:
        if name=='rolled':
            pick(w,'Cut 2');act(w,'Roll Back')
        edit(w)
        if name=='ready-point':opened(w)
        act(w,'Line')
        x,y=(620,459) if name=='rolled' else ((619,527) if 'point' in name else (619,476))
        mouse(w,x,y,'move')
        u=snap(w,'hover',True)
        if name!='rolled':snap(w,'ready',True,opened(w))
        mouse(w,x,y,'move')
        snap(w,'move',True)
        mouse(w,x,y)
        snap(w,'click',True)
