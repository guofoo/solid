import json,pathlib,os
p=pathlib.Path(__file__).parent
w={l.split(' ',1)[0]:json.loads(l.split(' ',1)[1]) for l in open(p/'verified.txt')}
paths=(p/'paths').read_text().splitlines()
with (p/'tracked-readouts.tsv').open('w') as out:
 print('origin','path','id','operation','input','result','window','mass','area centre','reason','raw','corrected','error','step',sep='\t',file=out)
 tab={(x[0],x[1]):x for l in open(p/'corpus.tsv') if len(x:=l.strip().split('\t'))>3}
 for l in open(p/'inventory.tsv'):
  flag,f,j,k,ins,status,*extra=l.strip().split('\t')
  if k in ('union','intersect'):continue
  name='stock'+str(paths.index(f))+'-'+j
  z=tab[f,j];u=w.get(name,{});print(flag,f,j,k,ins,status,*[u.get(key,'') for key in ('measure','body_mass','mass_note','build_state')],*z[4:8],sep='\t',file=out)
  if not u:print('no measurement',name,f)
  if u and (not u['status'].startswith('Selected '+z[2]) or (status=='EX' and 'about' in u['measure'])):print('row?',name,z[2],u['status'][:40])
