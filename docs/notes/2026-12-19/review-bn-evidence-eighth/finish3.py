from review import *
import collections
def num(n):
 f=D/'windows'/n/'saved.json'
 return [c['value'] for i in json.loads(f.read_text())['items'] if 'sketch' in i for c in i['sketch']['constraints'] if 'value' in c]
def states(n):
 return {v['step']:v for v in map(json.loads,(D/'windows'/n/'states').read_text().splitlines())}
for pre in ['r3','main','second']:
 print(pre)
 print('groups',collections.Counter((n.name.split('label-')[1].rsplit('-',1)[0],tuple(num(n.name))) for n in (D/'windows').glob(pre+'-canvas-*-label-*') if (n/'saved.json').is_file()))
 for case in ['change','queue200-size-after','queue200-value-space','queue200-size-none','target200-size-blank','repeat64-ReturnKey-blank','repeat64-Tab-blank','all-field','all-fieldcircle','all-fieldspace','featDepth','featØ60','emptyvalue','emptysize','editTrue','editFalse']:
  n=pre+'-'+case
  if not (D/'windows'/n/'saved.json').is_file():continue
  rows=states(n);v=next(rows[k] for k in ('after','answered','placed','saved') if k in rows)
  print(case, v['focus'],repr(v['value']),repr(v['size']),v['bar'][:34],num(n),repr(rows.get('saved-after',rows['saved'])['size']))
 for k in ['Line','Circle','Rectangle']:
  for suffix in ['ret','click']:
   n=pre+'-'+k+suffix;source=D/'windows'/n/'saved.json'
   if source.is_file():
    control=D/'windows'/('r3-'+k+suffix)/'saved.json'
    print(k,suffix,num(n),'identical',source.read_bytes()==control.read_bytes())
