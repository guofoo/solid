from loss import *
from heavyfield import runlarge
for hist in ['Undo','Redo']:
    for tool in ('Line','Path'):
        for key in ('ReturnKey','NumpadEnter','Escape','click'):
            for delayed in (False,True):
                try:probe('trial',hist,tool,key,delayed)
                except Exception:traceback.print_exc()
            a=r/'windows'/f'loss-trial-{hist}-{tool}-{key}'
            c=Path(str(a)+'-wait')
            if (a/'disk.solid').exists() and (c/'disk.solid').exists():say('EQUAL',a.name,digest(a/'disk.solid')==digest(c/'disk.solid'))
for mode in ('early','blur','late'):
    try:runlarge('trial',mode)
    except Exception:traceback.print_exc()
