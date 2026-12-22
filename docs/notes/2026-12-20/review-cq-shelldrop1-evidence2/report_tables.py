from score import *
import re,sys
def tsv(name):
 with (D/(name+'.tsv')).open() as f:return list(csv.reader(f,delimiter='\t'))[1:]
def log(name):
 for line in (D/(name+'.log')).read_text().splitlines():
  yield line.split(' ... ')[-1].split('\t')
def subset(f,tag):
 return [r[1:] for r in log(f) if r[0]==tag]
def arc():
 out=[]
 for a,b in [('main_matrix','fresh'),('main_extra','extra')]:
  new=tsv(b);old=tsv(a);first=list(csv.reader((D.parent/('extra.tsv' if b=='extra' else 'trial_matrix.tsv')).open(),delimiter='\t'))[1:]
  print('vs first',b,len(first),len(new),sum(x[:13]!=y[:13] for x,y in zip(new,first)))
  assert len(old)==len(new)
  for x,y in zip(new,old):
   assert x[:3]==y[:3]
   if abs(float(x[9]))>.5000001:
    out.append([b,*x[:10],*y[3:7],y[9],x[3:7]==y[3:7]])
 print(Counter((r[0],r[4],r[11],r[-1]) for r in out))
 save('half_step','group width sag open exact volume shown step hand delta steps main_exact main_volume main_shown main_step main_steps same',out)
def abc():
 a=[]
 for typ in ['CYL','EXT']:
  for name,role,deg,h,meas,ok in subset('rev' if typ=='CYL' else 'aux',typ):
   a.append([name,'extrusion' if (typ=='CYL')==(role=='parent') else 'cylindrical_spline',role,deg,h,meas,ok])
 rev=subset('rev','REV')
 rhead='kind parent degree requested measured shift tilt carrier reference proof angle distance misses accepted volume main_ok'
 for r in rev:
  if r[0] in ['cone','curved_rev']:a.append(['r12_bevel',r[0],'parent' if r[1]=='true' else 'candidate',r[2],r[3],r[4],r[13]])
 print('A',len(a),Counter((float(r[4])==0,r[-1]) for r in a))
 save('A','source type side degree requested measured accepted',a)
 save('A_depth','angle_fraction height depth proven verify_accepted',subset('rev','DEPTH'))
 save('B',rhead,[r for r in rev if r[1]=='true'])
 save('C','r h base origin pad max_diff max_signed_diff max_signed_err accepted_at_0_990_1001_2000nm',subset('rev','ROUND'))
 save('C_cylinder','r h cylinder_r max_error proof',subset('aux','ROUND2'))
 old=subset('old','TRIM');new=subset('rev','TRIM')
 print('D',len(old),len(new),sum(x!=y for x,y in zip(old,new)))
 save('D','r h depth open knot_ratio hand trial old',[x+[y[-1]] for x,y in zip(new,old)])
 rep=subset('repeat','REV')
 save('E',rhead,[r for r in rev if r[0] in ['shift','tilt','both','reverse']]+rep)
 save('E_normals','kind parent shift tilt station point normal expected dot angle class uv candidate_origin reference_origin',subset('repeat','AXIS'))
 save('plane','span dc tilt bend point parent_trim cavity_trim distance carrier reference main trial',subset('aux','PLANE'))
 save('F_feet','dx rejection',subset('rev','FOOT'))
 save('F_lip','n inner rejection treating_holes_as_solid',subset('rev','LIP'))
 print('E',Counter((r[0],r[13]) for r in rep))
def h():
 data={}
 for name in ['main','trial']:
  parts={};calls=[]
  for r in log(name+'_cost'):
   if r[0]=='PART':key=(r[1],r[2]);parts[key]=[]
   if r[0]=='CPU':parts[key].append(tuple(map(int,r[1:3])))
  for key,cs in parts.items():
   data.setdefault(key,[]).extend([len(cs),sum(t[0] for t in cs),sum(t[1] for t in cs)])
  print(name,len(parts),sum(len(v) for v in parts.values()),[k for k,v in parts.items() if len(v)!=1][:5])
  print('cpu',sum(x for v in parts.values() for x,y in v)*1e-6,sum(y for v in parts.values() for x,y in v)*1e-6)
  print('refusal',subset(name+'_syn','REJECT10'))
 save('H','path id main_calls user_us sys_us trial_calls trial_user_us trial_sys_us',[list(k)+v for k,v in data.items()])
def runs():
 for s in (D/'exits').read_text().splitlines():
  n,rc,elapsed=s.split()
  st=(D/(n+'.log')).read_text()
  result=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',st)
  print(n,rc,*[sum(int(r[i]) for r in result) for i in range(3)],elapsed)
for item in sys.argv[1:]:globals()[item]()
