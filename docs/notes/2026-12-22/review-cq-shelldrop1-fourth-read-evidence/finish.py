from analyse import *
from compare import *
def method():
 # Merge repeated held-constant checks, leaving setup attempts in logs.
 t=[]
 for tag in ['GAP','CTRL','LONG']:
  x,y,z=[rows(s,tag) for s in ['gap_before','gap_after','gap_words']]
  for a,b,c in zip(x,y,z):
   k=(2 if tag in ['LONG','GAP'] else 4)
   assert a[:k]==b[:k]==c[:k]
   match=lambda r:r[-1] in ('Ok(None)','None')
   t.append([tag,'_'.join(a[:k]),a[-1],b[-1],c[-1],match(b)!=match(c),b[-1]!=c[-1]])
 save('other_words','probe key before after undone moves reword',t)
 print('isolated',len(t),sum(i[-2] for i in t),sum(i[-1] for i in t))
 for n in ['after','before','words']:
  save('controls_'+n,'style axis place nominal measured inside carrier message',rows('gap_'+n,'CTRL'))
 vals=[]
 for l in (D/'special_charges.log').read_text().splitlines():
  t=l.split(' ... ')[-1]
  if t.startswith('BEGIN '):key=t.split()[1]
  if t.startswith('CHARGES '):
   real,_,trials=t[8:].partition(' [')
   vals.append([key,real,*re.findall(r'Ok\((None|Some\(".*?"\))\)',trials)] if trials else [key,real,'-','-','-'])
 save('charges','key checked no_eval_round no_d_round no_q_round',vals)
 print('charges',len(vals),sum(1 for r in vals if r[-1]=='None'),collections.Counter(map(len,vals)))
 animals=[]
 for l in (D/'generators.log').read_text().splitlines():
  t=l.split(' ... ')[-1]
  if t.startswith('BEGIN '):key=t.split()[1]
  if t.startswith('DEV\t'):animals.append([key,*t.split('\t')[1:]])
 save('generator','key shell inner endTilt maxD maxA midpointA sample',animals)
 t=rows('regap','SAMPLE')
 save('gap_samples','origin j class maxEval sample',t)
 print('above',len([r for r in t if r[2]!='Ok(Face)']))
 for side in ['before','after']:
  n='bracket_'+side
  if (D/(n+'.log')).exists():
   r=[l.split(' ',4)[1:] for l in (D/(n+'.log')).read_text().splitlines() if l.startswith('HITS ')]
   save(n+'_rays','axis p miss z',r)
 for n in ['repeat','routes']:
  out=[]
  for side in ['before','after']:
   items=rows(n+'_'+side, 'BUILT' if n=='repeat' else 'ROW')
   for r in items:out.append([side,*r])
  if n=='repeat':save('reopened','tree case exact volume area centre writtenV dV writtenA dA X dX Y dY Z dZ reason dims',out)
 strip=[]
 for s in ['before','after']:
  table=rows('routes_'+s,'ROW')[:47]+[[k,'refused','-','-',reason] for k,reason in rows('routes_'+s,'REJECT')]
  table.append(next(t for t in table if t[0]=='post_0_0'))
  for i in table:strip.append([s,i[0],i[1],i[2],i[3],i[-1]])
 save('stocks','tree key exact V A reason',strip)
 print('54',collections.Counter(i[2]for i in strip[:54]))
 for x in ['after','before']:
  print('words app',x,len(rows('prior_'+x,'BUILT')) if (D/('prior_'+x+'.log')).exists() else 0)
if __name__=='__main__':method();times()
