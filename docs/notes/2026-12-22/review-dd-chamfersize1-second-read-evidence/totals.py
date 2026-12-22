from analyze import *
def tab(n):return list(csv.DictReader(open(n+'.tsv'),delimiter='\t'))
write('surfaces','job tree case triangles zero open reused unbalanced'.split(),[[job,side,*l.split()[1:]] for job in ('later','extra','warm') for side in trees for l in lines(job,side) if l.startswith('SURF ')])
for j in ('width2','width3','opposite'):
 if not Path(j+'.tsv').exists():continue
 rows=[x for x in tab(j) if not x['case'].startswith(('stock','reopen'))]
 print(j,'legal losses',[(x['case'],x['trial_words']) for x in rows if float(x['trial_target'])>0 and x['main_route']!='failed' and x['trial_route']=='failed'][:5])
 print(j,'overbuilt',[x['case'] for x in rows if float(x['trial_target'])<0 and x['trial_route']!='failed'])
 g=[x for x in rows if float(x['trial_target'])>0 and x['trial_route']=='exact']
 print(j,len(g),sum(abs(float(x['trial_delta']))>float(x['trial_doubt'])+.001 for x in g), max((float(x['trial_delta']),x['case'])for x in g) if g else None)
 if j=='opposite':print('traces',Counter(x['trial_trace'][:45]for x in rows))
if Path('follow.tsv').exists():
 rows=tab('follow')
 for tree in ['main','trial']:
  print(tree,Counter((a[tree+'_route'],(float(a[tree+'_delta'])>float(a[tree+'_doubt'])+1e-7)) for a in rows if a[tree+'_route']!='failed'))
  print('paired miss',Counter(a[tree+'_route'] for a,b,c in zip(rows[::3],rows[1::3],rows[2::3]) if c[tree+'_route']=='exact' and b[tree+'_route']!='failed' and float(b[tree+'_delta'])>float(b[tree+'_doubt'])+1e-7))
for row in tab('hunt2'):
 if row['trial_route'] in ['L2','L3']:assert float(row['trial_delta'])<float(row['trial_doubt'])
# Lean convex shell bounds
from hand import hand
rr=[]
for s in (1.,1.99):
 v,remove=hand('Lean',s,240,128)
 for opened in [False,True]:
  area=(16-4*hypot(1,.25))*4
  base=v-area*(38 if opened else 36)
  # open: extend top by t=2, at most the top strip's cut lost
  l,h=base-remove-.05,base+(s*s if opened else 0)+.05
  tag=f'lean-shell-{s:g}-2-{str(opened).lower()}'
  for row in tab('later'):
   if row['case'].startswith(tag):
    value,e=map(float,[row['trial_value'],row['trial_doubt']])
    assert value-e<=l<=h<=value+e
    rr.append([row['case'],l,h,value,e,row['trial_route']])
write('bounds','case min max value error route'.split(),rr)
def runs():
 rows=[]
 for l in open('runs'):
  if not l.startswith('2026-'):continue
  date,time,id,exit,sec,_=l.split(' ',5)
  t=Path(id+'.log').read_text()
  m=re.search(r'(\d+) passed; (\d+) failed; (\d+) ignored;',t)
  nums=m.groups() if m else ['-','-','-']
  rows.append([date,time,id,exit,sec,*nums,sum(1 for line in t.splitlines() if ('ROW ' in line and ' | ' in line) or line.startswith(('DD Circle ','SAMPLE '))) if m and (id=='sections' or '-review' in id) else 0])
 write('runs','date PST id exit seconds pass fail ignored probe_rows'.split(),rows)
runs()
def panics():
 ps=[]
 for n in ['T'+str(k) for k in range(1,9)]+['N'+str(k) for k in range(1,6)]+['L3','L3b','N5all']:
  log=Path(n+'.log')
  if not log.exists():continue
  s=log.read_text()
  m=re.search("thread '([^']+)'.*?panicked at ([^\n]+)\n([^\n]+)",s)
  if m:ps.append([n,*m.groups()])
 write('panics',['id','test','location','line'],ps)
panics()
e=[]
for name,job,key in [('Ready','ends2','ready'),('FinishWidth','width2','120 false 1.6'),('Varying','ends2','saved'),('Curved','ends2','curve10'),('Rail','ends2','rail'),('Blend','additional','short-1-3'),('General','additional','tiny-hole-0'),('Triangles','later','circle-pattern-false 0'),('Finish','additional','short-2-4'),('Explained','ends2','shell 1 0.58'),('Explained','later','draft 0'),('CurvedRibContact','ends2','curved-rib'),('MeshOnly engine','ends2','mesh-only')]:
 x=next(v for v in tab(job) if v['case']==key)
 e.append([name,job,key,x['trial_target']]+[x[t+'_'+h]for t in ('main','trial') for h in ('route','value','doubt','readable','words')])
write('class','end table case at_Size M_route M_value M_error M_display M_reason S_route S_value S_error S_display S_reason'.split(),e)
ledger=[]
for l in lines('later','reviewS'):
 if 'BEGIN lean-shell-' in l:
  name=l.split('BEGIN ')[-1];hit=False;band=0.
 if l=='METER HIT':hit=True
 if l.startswith('METER band '):band=float(l.split()[2])
 if l.startswith('METER placed '):placed=float(l.split()[2])
 if re.match('METER L[23] ',l):allow=float(l.split()[2])
 if l.startswith('METER digits '):terms=list(map(float,l.split()[2:]))
 if l.startswith('ROW lean-shell-'):
  row=next(x for x in tab('clean') if x['case']==name)
  entry=next(x for x in tab('later') if x['case']==name)
  assert all(row[k]==entry[k] for k in ['trial_value','trial_doubt','trial_route'])
  assert abs(terms[4]-placed-allow-band)<1e-7
  ledger.append([name,hit,allow,placed,band,*terms,row['trial_doubt']])
write('ledger','case hit chamfer placement band outer inner walls tangent final_finish subtotal shown_error'.split(),ledger)
assert len(ledger)==8
