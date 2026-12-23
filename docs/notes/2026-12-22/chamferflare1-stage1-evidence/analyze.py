import csv,collections,sys,pathlib,math
p=pathlib.Path(__file__).parent
def write(name,rows):
 if not rows:return
 with open(p/(name+'.tsv'),'w') as f:
  w=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t');w.writeheader();w.writerows(rows)
def read(name):
 data={}
 for line in open(p/(name+'.out')):
  if line.startswith('DATA\t'):
   r=dict(zip('tag id route v dv stepV writtenV a da stepA writtenA rawV rawA sentence'.split(),line.rstrip('\n').split('\t')))
   del r['tag']
   if r['id'].startswith('C-cyl-') and name in ('base','E','T','D','wide','linksbase'):
    # All twelve are L2 in linksbase (ROUTE true false); the size
    # sentence alone gives no route. Verify the measures are identical.
    trace=(p/'linksbase.out').read_text().split('STARTROW '+r['id']+'\n')[1].split('STARTROW ')[0]
    assert "ROUTE true false" in trace and r['v'] in trace
    r['route']='L2'
   if r['route']=='mesh':
    r['route']='forced' if '-plain-' in r['id'] else 'L4' if r['id'].startswith('C-') or r['id']=='named' else 'filletMesh' 
   data[r['id']]=r
  if line.startswith('REUSE\t'):
   _,id,old=line.rstrip('\n').split('\t')
   data[id]=dict(data[old],id=id)
 return data
def analyze(name):
 data=read(name)
 rows=[]
 for t in csv.DictReader(open(p/'truth.tsv'),delimiter='\t'):
  if t['id'] not in data:continue
  r={**t,**data[t['id']]}
  for q in ['V','A']:
   v=q.lower();key='class'+q
   r.update({key:'refused','offset'+q:'-', 'inside'+q:'-', 'half'+q:'-', 'full'+q:'-'})
   if r['route']=='refused':continue
   truth=float(r[q]);delta=float(r[v])-truth;e=float(r['d'+v])
   r['offset'+q]=delta
   # Ignore the last few floating point spacings of the independent integral
   inside=abs(delta)<=e+32*math.ulp(truth)
   r['inside'+q]=inside
   r[key]=('exact' if r['route']=='exact' else 'tri')+('Right' if abs(delta)<=.0005 else 'Inside' if inside else 'Outside')
   if r['written'+q]!='-':
    gap=abs(float(r['written'+q])-truth)
    r['half'+q]=gap<=float(r['step'+q])/2+1e-10
    r['full'+q]=gap<=float(r['step'+q])+1e-10
  rows.append(r)
 write(name,rows)
 write(name+'Outside',[r for r in rows if r['insideV']==False or r['insideA']==False])
 print(name,len(rows))
 for op in ['C','F','all','natural']:
  a=[r for r in rows if (r['mode']!='mesh' if op=='natural' else op=='all' or op==r['op'])]
  print(op,len(a),dict(collections.Counter(r['route'] for r in a)))
  for q in ['V','A']:
   print(q,dict(collections.Counter(r['class'+q] for r in a)),[sum(r[k+q]==False for r in a) for k in ['inside','half','full']])
 return {r['id']:r for r in rows}
def compare(names,tracked=False):
 base=read(names[0]) if tracked else analyze(names[0])
 rows=[]
 for name in names[1:]:
  data=read(name) if tracked else analyze(name)
  delta=[];counts=collections.Counter()
  for id,r in data.items():
   if id not in base:continue
   old=base[id]
   diff=[k for k in ['route','v','dv','a','da','stepV','stepA','writtenV','writtenA','sentence'] if r[k]!=old[k] and (k in ['route','sentence'] or '-' in (r[k],old[k]) or abs(float(r[k])-float(old[k]))>1e-8)]
   row={'id':id,'trial':name,'changed':','.join(diff)}
   for label,entry in [('from',old),('to',r)]:
    row.update({label+k:v for k,v in entry.items() if k!='id' and (tracked or k in ['classV','v','dv','classA','a','da','route','writtenV','writtenA','stepV','stepA','sentence'])})
   if not tracked:
    row['V']=r['V'];row['A']=r['A']
    counts[old['classV']+'>'+r['classV']]+=1
   rows.append(row)
   if diff:delta.append(row)
  print(name,len(data),'changed',len(delta),dict(counts))
  write(name+'Changed',delta)
 write('trackedPairs' if tracked else 'pairs',rows)
if __name__=='__main__':
 compare(sys.argv[1:],sys.argv[1].endswith('Tracked'))
