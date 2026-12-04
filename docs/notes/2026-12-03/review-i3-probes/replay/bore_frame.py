from pathlib import Path
import os
p=Path(os.environ['O'])/'probes2'
base=(p/'window_bore.py').read_text().split("with opened('bore-delete'")[0]
exec(compile(base,'controls','exec'))
with opened('bore-local',(block,hole)) as w:
    w.press('Iso');w.select('Hole 1');w.volume(24000-1280*math.pi);w.key('Escape');w.press('Hole')
    w.frame('bore-before')
    for dx,dy in [(0,-90),(0,-60),(15,-115),(-15,-70)]:
        x,y=w.at(dx,dy);w.rc('mouse','k=move',f'x={x}',f'y={y}','wait=1')
        print('LOC',dx,dy,'actual',x,y, [l.strip() for l in w.ui().splitlines() if '869 ' in l],flush=True)
    dx,dy=map(int,os.environ.get('I2_AT','0 -90').split());x,y=w.at(dx,dy);w.click((x,y));tree=w.ui()
    print('CLICK',dx,dy, [l.strip() for l in tree.splitlines() if '869 ' in l],flush=True)
    if 'starts on its outside' in tree:
        w.frame('bore-refused');w.press('Delete');print('DELETE',summary(w),flush=True);d=w.save();print('SAVED',[i['name'] for i in d['items']],flush=True)

