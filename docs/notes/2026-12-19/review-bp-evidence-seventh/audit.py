from read7 import *
from collections import Counter
def norm(p):
 s=p.read_text()
 for n in names(p):
  for k in ['removed_owners','removed_repeats']:
   if k in n:
    part=',"'+k+'":'+json.dumps(n[k],ensure_ascii=False,separators=(',',':'))
    assert part in s,(p,k,part)
    s=s.replace(part,'',1)
 return s.encode()
def desc(p):return [n['description'] for n in names(p)]
def audit():
 a=[x for x in (E/'ends.txt').read_text().splitlines() if x.endswith('quit 0 pgrep absent')]
 files={p.parent.name:p for p in E.glob('*/app.txt')}
 print('windows',len(a),len(files))
 for line in a:
  k,pid,*_=line.split(); txt=files.pop(k).read_text()
  assert f'[makepad-remote] pid={pid}' in txt and 'remote quit' in txt,k
 print('pending',list(files))
 counts=Counter();changed=[];body=[]
 for p in sorted(E.glob('*/*.solid')):
  if p.name=='part.solid' or p.parent.name=='parts':continue
  body.append(str(p))
  lab=p.parent.name
  if lab.startswith(('returned-','bad-')) or '-head' not in lab:continue
  q=E/lab.replace('-head','-main')/p.name
  if not q.exists():print('MISSING',lab,p.name);continue
  key='edge' if lab.startswith('edge') else 'primary'
  counts[key+'-paired']+=1
  if p.read_bytes()==q.read_bytes():counts[key+'-identical']+=1
  if norm(p)==norm(q):counts[key+'-strip']+=1
  else: print('DIFF',lab,p.name,desc(p),desc(q))
  if desc(p)==desc(q):counts[key+'-descriptions']+=1
  seed=p.parent/'input.solid'
  if seed.exists() and desc(seed)!=desc(p):changed.append(str(p))
 print(counts,'changed vs input',changed)
 (E/'volume-list').write_text(''.join(f+'\n' for f in body))
 print('volume-list',len(body),len({Path(x).read_bytes() for x in body}))
 print('json',len(list(E.glob('*/*.json'))))
 for p in sorted(E.glob('ctrl-*-head/removed.json')):
  raw=data(p);words=[x['name'] for x in raw if x['role']=='static_text' and x['name']]
  want=next(i.strip().split('", "')[-1].split('")')[0] for i in (E/'trial/crates/model/tests/removealone1.rs').read_text().splitlines()[1105:1112] if 'Feature::'+p.parent.name.split('-')[1]+',' in i)
  print('ASSERT',p.parent.name,any(want in t for t in words),want,words[:1])
if __name__=='__main__':audit()
