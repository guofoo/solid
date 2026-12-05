from pathlib import Path
from parts import box
import json,sys
o=Path(__file__).resolve().parents[1];path=o/'behavior';path.mkdir(exist_ok=True)
p=path/'mixed-selection.solid';d=json.loads((o/'parts/ball-trim-pole.solid').read_text());d['items'].append(box(5,10,10,10,name='Control box',pos=(40,0,0)));d['next_id']=6;p.write_text(json.dumps(d,indent=2))
# Reuse the same hidden-window driver, including its fact deadlines and finally/quit/pgrep.
s=(o/'probes/window.py').read_text()
at="finished=wait(name+' final body measurements'"
i=s.index(at);s=s[:i]+'''if os.getenv('W_SWITCH'):
    wait('sphere preview exists',tree,lambda s:'checking exact geometry' in s or 'mm, volume 0 mm3' in s)
    for ix,(target,truth) in enumerate([('Control box','volume 1000 mm3'),('Feature 4','volume 0 mm3'),('Control box','volume 1000 mm3')]):
     rc('ui','act','q=role=button name="'+target+'"','press','wait=1')
     check=wait('final selection '+target+' with '+truth,tree,lambda s:truth in s and 'static_text "checking exact geometry' not in s)
     print('SWITCH',ix,target,truth,flush=True)
     (win/(src.stem+'-'+str(ix)+'.ui')).write_text(check)
    return
   '''+s[i:]
import os
os.environ.update(W_SWITCH='1',W_SERIES='-selection')
sys.argv=['window','head',str(p)+'#Feature 4']
exec(compile(s,str(o/'probes/window.py'),'exec'))
