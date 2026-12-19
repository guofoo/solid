import os,csv,json,collections,math,re
from pathlib import Path
D=Path(os.environ['D'])
src=(D/'analyze.py').read_text().split('m=process(')[0].replace("D/('wide.out' if wide else 'mirror.out')","D/(mode+('-wide.stdout' if wide else '-mirror.stdout'))").replace("D/('width.tsv' if wide else 'frame_cells.tsv')","D/(mode+('-wide.tsv' if wide else '-mirror.tsv'))")
exec(src)
def write(key,fields,rows):
 with open(D/(key+'.tsv'),'w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(fields.split());w.writerows(rows)
 print(key,len(rows),collections.Counter(r[-1] for r in rows))
def read(path):
 return list(csv.reader(open(D/path),delimiter='\t'))
modes=['baseline','opened','legacy','new']
sheets={}
for mode in modes:
 if not (D/(mode+'-wide.stdout')).exists():break
 for wide in (False,True):
  sections=process(wide)
  assert len(sections)==(558 if wide else 972)
  sheets[mode,wide]=sections
def bits(x):
 return [x[k] for k in 'exact volume_mm3 delta_centroid z_section tool_centroid edge_section message'.split()]
def delta(x,y):
 if bits(x)==bits(y):return 'same'
 if x['built']!=y['built']:return 'lost' if y['built']=='no' else 'recovered'
 if x['built']=='no':return 'failure changed'
 if x['volume_mm3']!=y['volume_mm3'] and ('NA' in (x['volume_mm3'],y['volume_mm3']) or abs(float(x['volume_mm3'])-float(y['volume_mm3']))>.0001):return 'volume'
 return 'moved'
def identity(x):
 return '-'.join(x[k] for k in ('repeat instance row change' if 'repeat' in x else 'stock whole through made_keep row change').split())
def short(x):return [x[k] for k in 'volume_mm3 delta_centroid message'.split()]
def extra(name,sec):
 return read(name+'-'+sec+'.stdout')
radial=[];changes=[];opened=[];travel=[];keep=[];files=[]
for wide in (False,True):
 sec='wide' if wide else 'mirror'
 if ('opened',wide) not in sheets:continue
 for x,y in zip(sheets['baseline',wide],sheets['opened',wide]):
  assert identity(x)==identity(y)
  opened.append([identity(x),x['pick'],x['hand_mm3'],*short(x),*short(y),delta(x,y)])
 for mode in ['legacy','new']:
  if (mode,wide) not in sheets:continue
  checks=collections.defaultdict(dict);fresh={}
  for row in read('control2.stderr' if wide and mode=='new' and (D/'control2.stderr').exists() else mode+'-'+sec+'.stderr'):
   if not row:continue
   if row[0] in ['REOPEN','DIRECT']:checks['-'.join(row[1:6])][row[0]]=row[6:]
   if row[0]=='FRESH' and wide:fresh['-'.join(row[1:5])]=row[5:]
  for x,y in zip(sheets['baseline',wide],sheets[mode,wide]):
   assert identity(x)==identity(y)
   case=identity(x)
   if x['row'] in ['Up','Shell','Chamfer','Fillet']:
    changes.append([mode,case,*short(x),*short(y),delta(x,y)])
   if not wide:
    recheck='-'
    if x['change']=='toggle':
     chk=checks[case[:-7]]
     recheck='same' if chk['REOPEN']==chk['DIRECT'] else 'different'
    keep.append([mode,case,x['pick'],y['hand_mm3'],y['want'],*short(x),*short(y),recheck,delta(x,y),y['verdict']])
   else:
    freshrow=fresh.get(case)
    against='-'
    if freshrow:
     same,exact,vol,dv,centroid,section,why=freshrow
     good=abs(float(vol)-float(y['volume_mm3']))<.0001 and not why and y['built']=='yes'
     if good:good=math.dist(json.loads(centroid),json.loads(y['delta_centroid']))<.03 if x['row']!='Shell' else json.loads(section)==json.loads(y['z_section'])
     against='pass' if good else 'different'
    travel.append([mode,case,x['pick'],y['hand_mm3'],y['want'],*short(x),*short(y),freshrow[2] if freshrow else '-',freshrow[4] if freshrow else '-',against,delta(x,y) if mode=='legacy' else y['verdict']])
N=50000
hole=sum(2*math.cos(z)**2*(math.sqrt(36-math.sin(z)**2)-3)*math.pi/N for i in range(N) for z in [(i+.5)*math.pi/N-math.pi/2])
print('radial hand',hole)
for name in modes[1:]:
 if not (D/(name+'-original.stdout')).exists():continue
 for a,b in zip(extra('baseline','original'),extra(name,'original')):
  if name=='opened':opened.append(['-'.join(a[:4]),a[7],'-',a[10],a[12],a[-1],b[10],b[12],b[-1],'same' if a==b else 'different'])
  changes.append([name,'-'.join(a[:4]),a[10],a[12],a[-1],b[10],b[12],b[-1],'same' if a==b else 'different'])
 for a,b in zip(extra('baseline','radial'),extra(name,'radial')):
  def exact(source):
   return next(v for v in read(source+'-radial.exact') if v[1]==a[0]+'-Radial-'+a[1]+'.solid.unchecked')
  x,y=exact('baseline'),exact(name)
  hand=math.pi*36*20*(1+int((a[0]=='Radial-true')^(a[1]=='toggle')))-hole
  r=['-'.join(a[:2]),a[3],x[3],a[-1],b[3],y[3],b[-1],'same' if x[4]==y[4] and abs(float(x[2])-float(y[2]))<.0001 and (x[3]==y[3] or math.dist(json.loads(x[3]),json.loads(y[3]))<.03) else 'different']
  if name=='opened':opened.append([r[0],'radial',round(hand,7),*r[1:]])
  else:radial.append([name,*r])
# derive all frame access sites from the pinned git tree
readers=[]
for raw in open(D/'readers3.txt'):
 rev,path,number,line=raw.strip().split(':',3)
 if 'item_frames.get' not in line:continue
 which={'face_plane.rs':'Extrude','bindings.rs':'Hole','hole_placement.rs':'Hole','radial_hole.rs':'Radial'}[Path(path).name]
 for idx in [True,False]:
  case='Radial-'+str(idx).lower()+'-made' if which=='Radial' else 'Boss-false-false-'+str(idx).lower()+'-'+which+'-made'
  sample=next(r for r in opened if r[0]==case)
  readers.append([path,number,case,*sample[3:]])
write('reader_rows','reader line case old_volume old_centroid old_reason open_volume open_centroid open_reason result',readers)
fields=[]
for sec in ('mirror','wide','original'):
 def fields_of(mode):
  return {tuple(r[1:-1]):r[-1] for r in read(mode+'-'+sec+'.stderr') if r and r[0]=='FIELDS'}
 a,b=fields_of('baseline'),fields_of('opened')
 for key,v in a.items():
  parts=v.split(')) ');other=b[key].split(')) ')
  fields.append(['-'.join(key),v,b[key],'same' if v==b[key] else 'repair grid only' if parts[0]==other[0] and len(parts)>1 else 'field change'])
write('field_values','case main_entry_centre_replacement opened_entry_centre_replacement comparison',fields)
for r in readers:opened.append(['reader '+r[0]+':'+r[1],r[2],'-',*r[3:]])
readparts=read('parts.tsv')
for line in readparts:
 path,base,copies=line
 idx=next(i for i,r in enumerate(readparts) if r[0]==base) if 'readparts' in globals() else None
 if idx is None:readparts=read('parts.tsv');idx=0
 aa,bb=[D/q/(str(idx)+'.tsv') for q in ['baseline_corpus','law_corpus']]
 if not aa.exists() or not bb.exists():continue
 a=aa.read_text();b=bb.read_text()
 if '\tfalse\t' in a or '\tfalse\t' in b:
  a,b=[(D/q/aa.name).read_text() for q in ('main_final','law_final')]
 def summary(t):return ' | '.join(row.replace('\t',' ') for row in t.splitlines())
 changes.append(['corpus',path,len(a.splitlines()),summary(a),'',len(b.splitlines()),summary(b),'','same' if a==b else 'different'])
 if copies:
  for i in copies.split(','):opened.append([path+' #'+i,'tracked','-',len(a.splitlines()),summary(a),'',len(b.splitlines()),summary(b),'','same' if a==b else 'different'])
 if True:
  eq=aa.with_suffix('.solid.unchecked').read_bytes()==bb.with_suffix('.solid.unchecked').read_bytes()
  files.append(['corpus',path,'-','-','-','-','same' if eq else 'different'])
if (D/'law_extra/0.tsv').exists():
 a,b=[(D/x/'0.tsv').read_text() for x in ['base_extra','law_extra']]
 opened.append(['crates/model/tests/copywords/chamfer.solid #6','tracked','-',len(a.splitlines()),summary(a),'',len(b.splitlines()),summary(b),'','same' if a==b else 'different'])
if (D/'gate-volumes.stdout').exists():
 for line in (D/'main/tools/gate/volumes.txt').read_text().splitlines():
  if line and not line.startswith('#'):changes.append(['volumes',line,'','','','','','','same' if 'all as recorded' in (D/'gate-volumes.stdout').read_text() else 'check gate'])
if (D/'rejections.stdout').exists():
 for name,file,err in read('rejections.stdout'):
  raw=(D/name/file).read_bytes();d=json.loads(raw)
  marks=[p['fixed_to'] for i in d['items'] for p in i.get('pick_names',[]) if p and 'fixed_to' in p]
  old=(D/'baseline'/file).read_bytes()
  if any(marks):result='refused' if d['version']==46 and 'newer version' in err else 'check'
  elif not marks:result='same' if raw==old else 'different'
  else:result='explicit empty' if not err and d['version']<46 else 'check'
  files.append([name,file,d['version'],str(marks),raw==old,err,result])
for file in sorted((D/'opened').iterdir()):
 data=file.read_bytes();doc=json.loads(data)
 eq=data==(D/'baseline'/file.name).read_bytes()
 files.append(['opened',file.name,doc['version'],'[]' if b'fixed_to' not in data else 'marked',eq,'','same' if eq and b'fixed_to' not in data else 'different'])
write('radial_toggles','source case old_volume old_centroid old_reason law_volume law_centroid law_reason result',radial)
write('law2_open','case pick hand_volume main_volume main_centroid main_reason open_volume open_centroid open_reason result',opened)
write('law2_keep','source case pick hand_volume expected main_volume main_centroid main_reason law_volume law_centroid law_reason reopened comparison result',keep)
write('law2_travel','source case pick hand_volume expected main_volume main_centroid main_reason law_volume law_centroid law_reason fresh_volume fresh_centroid control result',travel)
write('law2_else','source case old_volume old_centroid old_reason law_volume law_centroid law_reason result',changes)
write('law2_file','source case version marks byte_equal main_response result',files)
