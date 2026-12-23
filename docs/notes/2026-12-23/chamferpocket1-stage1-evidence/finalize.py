import os,csv,collections,statistics,re,struct,pathlib
D=pathlib.Path(os.environ['D'])
def table(name):
 return list(csv.DictReader(open(D/name),delimiter='\t'))
def write(name):
 return csv.writer(open(D/name,'w'),delimiter='\t',lineterminator='\n')
def f32(x):return struct.unpack('f',struct.pack('f',float(x)))[0]
def seams(path):
 pts=[];tri=[];edges=collections.defaultdict(list);flat=0
 for line in open(path):
  a,*xs=line.split()
  t=[tuple(f32(x) for x in xs[i:i+3]) for i in (0,3,6)]
  if len(set(t))!=3:flat+=1;continue
  for p,q in zip(t,t[1:]+t[:1]):edges[tuple(sorted((p,q)))].append(1 if p<q else -1)
 bad=[(k,len(v)) for k,v in edges.items() if len(v)!=2 or sum(v)!=0]
 return [flat,len(bad),max((n for k,n in bad),default=0),str(bad[:3])]
w=write('seams.tsv');w.writerow(['tree','key','collapsedF32','badF32','maxUses','witness'])
for tag in ['base','K','V']:
 for r in table(tag+'/class-audit.tsv'):
  if r['route']=='about' and r['g' if 'g' in r else 'key'].endswith('-0.00000-final'):w.writerow([tag,r['key'],*seams(D/tag/(r['key']+'.facets'))])
w=write('class-summary.tsv')
w.writerow(['tree','case','finish','right','explained','wrong','at','+0.001','+0.1','+1'])
for tag in ['base','K','V']:
 rows=table(tag+'/class-audit.tsv')
 for case in list(dict.fromkeys(r['key'].split('-')[0] for r in rows))+['ALL']:
  for kind in ['chamfer','fillet','both']:
   part=[r for r in rows if (case=='ALL' or case==r['key'].split('-')[0]) and (kind=='both' or kind in r['key'])]
   counts=collections.Counter(r['result'] for r in part)
   w.writerow([tag,case,kind,counts['right'],counts['said'],counts['wrong']]+([r['result']+' '+r['route'] for r in part] if len(part)==4 else []))
for tag in ['K','V']:
 for table_name in ['class','below','pocket']:
  old=table('base/'+table_name+'-audit.tsv');new=table(tag+'/'+table_name+'-audit.tsv')
  assert [r['key'] for r in old]==[r['key'] for r in new]
  print(tag,table_name,'lost',[(a['key'],b['result']) for a,b in zip(old,new) if a['result']=='right' and b['result']!='right'],'new exact',sum(a['route']!='exact' and b['route']=='exact' for a,b in zip(old,new)))
if (D/'check.tsv').exists():
 data=table('check.tsv')
 for i in (0,10):
  ns=[float(r['mean_us']) for r in data[i:i+10]]
  print('isolated',i,min(ns),statistics.median(ns),max(ns))
w=write('runs.tsv');w.writerow(['name','date','exit','elapsed_seconds','user_seconds','system_seconds','result','command'])
for line in (D/'runs.txt').read_text().splitlines():
 name,date,code,sec,cmd=line.split(' | ')
 content=(D/(name+'.log')).read_text()
 results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',content)
 if results:count='%d passed %d failed %d ignored'%tuple(sum(map(int,column)) for column in zip(*results))
 elif 'volumes: 39 bodies compared' in content:count='39/39'
 elif name=='base-class':count='40 rows then Rib stock refused'
 elif name in ['assert-base','assert-restored2','assert-K']:count='11 checked, '+('2' if name=='assert-K' else '10')+' failed'
 elif name=='prism-control':count='61 builds, audit failed'
 elif code!='0':count='failed, see log'
 elif name=='prism-audit':count='61 rows'
 elif name=='quadrature':count='100 rows'
 elif name=='near':count='84 rows'
 elif name=='listcheck':count='240 rows'
 elif name=='restored-pocket2':count='22 rows'
 elif name=='assert-V':count='11 passed'
 elif 'audit' in name:count='122 rows'
 elif 'compare' in name:count='329 bodies'
 elif 'select' in name:count='20 files'
 elif ('bench' in name or 'measure' in cmd or 'timecheck' in cmd) and re.search(r'\s+(\d+) /.*tsv',content):count=str(int(re.search(r'\s+(\d+) /.*tsv',content)[1])-1)+' rows'
 else:count='1 command'
 def secs(k):
  res=re.findall('^'+k+r'\s+([\d.]+)',content,re.M);return res[-1] if res else '-'
 w.writerow([name,date,code,sec,secs('user'),secs('sys'),count,cmd.replace(str(D),'$D')])
