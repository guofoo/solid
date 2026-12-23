import json,sys,csv,os,collections,statistics as st
d=os.environ['D']
def read(tag,name):
 return list(csv.DictReader(open(d+'/'+tag+'/'+name+'.tsv'),delimiter='\t'))
base=read('base','tracked')
if len(sys.argv)==1:
 c=collections.Counter(r['file'] for r in base)
 with open(d+'/bench.txt','w') as out:
  for typ in ['C','F']:
   rr=[r for r in base if r['route']=='exact' and r['type']==typ and c[r['file']]==1 and any(('fillet' in i or 'chamfer' in i) and not i.get('suppressed') for i in json.load(open(r['file']))['items'])]
   rr.sort(key=lambda r:int(r['cpu_us']))
   for r in rr[:10]:print(r['file'],file=out)
   print(typ,len(rr),[r['cpu_us'] for r in rr[:10]])
 sys.exit()
for tag in sys.argv[1:]:
 trial=read(tag,'tracked')
 def key(r):return r['file'],r['id']
 def fields(r):return [v for k,v in r.items() if k!='cpu_us']
 a,b=[{key(r):r for r in rows} for rows in [base,trial]]
 print(tag,len(set(k[0] for k in b)),len(b),collections.Counter(r['route'] for r in b.values()))
 with open(d+'/'+tag+'/diff.tsv','w') as out:
  print('file','id','field','base','trial',sep='\t',file=out)
  for k in sorted(set(a)|set(b)):
   if k not in a or k not in b: print(*k,'missing',k in a,k in b,sep='\t',file=out);continue
   for col in a[k]:
    if col!='cpu_us' and a[k][col]!=b[k][col]:print(*k,col,a[k][col],b[k][col],sep='\t',file=out)
 for table in ['class-audit','below-audit','pocket-audit']:
  for label in ['chamfer','fillet']:
   sub=[r for r in read(tag,table) if label in r['key']]
   print(table,label,collections.Counter((r['result'],r['route']) for r in sub))
 if not os.path.exists(d+'/'+tag+'/bench.tsv'):continue
 with open(d+'/'+tag+'/cost.tsv','w') as out:
  print('file','type','base_us','trial_us','delta_us',sep='\t',file=out)
  for kind in ['C','F']:
   sums=[0,0]
   for file in open(d+'/bench.txt').read().splitlines():
    if not any(r['type']==kind and r['file']==file for r in base):continue
    x,y=[st.median([int(r['cpu_us']) for r in read(t,'bench') if r['file']==file]) for t in ['base',tag]]
    print(file,kind,x,y,y-x,sep='\t',file=out)
    sums[0]+=x;sums[1]+=y
   print(kind,sums,sums[1]/sums[0]-1)
