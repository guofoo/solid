from pathlib import Path
import os
p=Path(os.environ['O'])/'probes2'
exec(compile((p/'real_window.py').read_text().split('arg=os.environ')[0],'controls','exec'))
hole=item(2,'Hole 1',hole=dict(source=1,diameter=16.,depth=None,at=dict(point=[0.,10.,0.],normal=[0.,1.,0.])))
with opened('bore-delete',(block,hole)) as w:
    w.press('Iso');w.select('Hole 1');w.volume(24000-1280*math.pi);w.key('Escape');w.press('Hole')
    tested=[];seen=set()
    for dy in [-90,-80,-70,-100,-110,-60,-120,-50,-130,-40,-140,-30,0,-150]:
        for dx in [0,12,-12,24,-24,36,-36]:
            x,y=w.at(dx,dy)
            w.rc('mouse','k=move',f'x={x}',f'y={y}','wait=1');tree=w.ui()
            rows=[l.strip() for l in tree.splitlines() if re.search(r'static_text ".*(?:bore|cylindrical|round face|wall of Hole|inside of Hole|cylinder)',l,re.I)]
            hover=[l for l in rows if '11,869' not in l and 'offscreen' not in l]
            for line in hover:
                clean=line.split('static_text ')[1].split('" ')[0]
                if clean not in seen:print('HOVER',dx,dy,line,flush=True);seen.add(clean)
            if any(re.search(r'wall|bore|cylindrical|cylinder',l,re.I) and '3D view' not in l for l in hover):
                w.click((x,y));t=w.ui();tested.append((dx,dy))
                print('CLICK',dx,dy,summary(w),flush=True)
                if 'starts on its outside' in t:
                    w.frame('bore-refused');w.press('Delete');print('DELETE',summary(w),flush=True);d=w.save();print('SAVED items',[i['name'] for i in d['items']],flush=True);break
                raise AssertionError('candidate face was not the refused bore')
        else:continue
        break
    print('tested',tested,flush=True)

