from report_tables import *
def classify():
 m,n=load('main'),load('trial')
 rows=[]
 for k in m:
  a,b=m[k],n[k]; worst=0; theo=0; planned=0
  if 'bev' in k:
   name,c,t,op=k.split('_')
   c,t=float(c),float(t)
   planned=max(0,c-(2-math.sqrt(2))*t)
   if name=='cylbev' and int(op)>=2:planned=c+(math.sqrt(2)-1)*t
   theo=(2*t-c)/math.sqrt(2)
   if a[0]=='wrong':
    assert abs(theo-float(a[4]))<1e-6
  if a[0]=='wrong' and b[1]=='triangles':
   val=float(re.search('measures (.*) mm at',b[5])[1])
   assert theo-.0005<=val<t
  if 'plate' in k:theo=2.5/math.sqrt(2);planned=1.5-2*(2-math.sqrt(2))
  rows.append([k,planned,theo,hand(k),a[0],a[1],b[0],b[1],*([b[5]] if b[1]=='triangles' else [''])])
 save('F_check','case leg if_dropped hand main main_route trial trial_route warnings',rows)
 for name in ['main','trial']:
  vals=[]
  for r in log(name+'_F'):
   if r[0]=='FROW':
    v=hand(r[1]);vals.append([r[1],v,r[2],*r[3:7],(float(r[5])-v)/float(r[6])])
  save(name+'_display','case hand exact volume area shown step steps',vals)
  print(name,Counter((r[2],abs(r[-1])>0.5) for r in vals))
 for tag in ['trial','main']:
  other=[]
  for r in log(tag+'_F'):
   if r[0]=='FROW' and 'plate' in r[1]:
    vol,area=plate(float(r[1].split('_')[-1]))
    other.append([tag,r[1],r[3],vol,r[4],area,r[8]])
  save(tag+'_plate','tree case volume hand_v area hand_a text',other)
 for x in ['main','trial']:
  seen=Counter()
  for row in (D/(x+'_G.tsv')).read_text().splitlines():
   path,lineno,v,t=row.split('\t',3)
   if path.startswith('docs/notes/'):path='docs/notes'
   if re.sub('[,_ ]','',v).startswith(('20030','19685','20034','19688')):seen[path]+=1
  print(x,seen)
classify()
